use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MAX_REQUEST_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookCommand {
    Health,
    Status,
    Trigger { auto_fill: bool, auto_replay: bool },
    AutoFill,
    Replay,
    Clear,
}

#[derive(Debug, Clone)]
pub struct WebhookResponse {
    pub status_code: u16,
    pub body: String,
}

impl WebhookResponse {
    pub fn ok_json(body: String) -> Self {
        Self {
            status_code: 200,
            body,
        }
    }

    pub fn error_json(status_code: u16, message: &str) -> Self {
        let escaped = serde_json::to_string(message).unwrap_or_else(|_| "\"error\"".to_string());
        Self {
            status_code,
            body: format!("{{\"ok\":false,\"error\":{}}}", escaped),
        }
    }
}

pub type WebhookHandler = Arc<dyn Fn(WebhookCommand) -> WebhookResponse + Send + Sync + 'static>;

pub struct WebhookServer {
    port: u16,
    running: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl WebhookServer {
    pub fn start(port: u16, handler: WebhookHandler) -> std::io::Result<Self> {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let listener = TcpListener::bind(addr)?;
        let bound_port = listener.local_addr()?.port();
        listener.set_nonblocking(true)?;

        let running = Arc::new(AtomicBool::new(true));
        let thread_running = Arc::clone(&running);

        let handle = thread::spawn(move || {
            while thread_running.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _peer)) => {
                        handle_client(stream, &handler);
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(35));
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(80));
                    }
                }
            }
        });

        Ok(Self {
            port: bound_port,
            running,
            handle: Some(handle),
        })
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for WebhookServer {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedRequest {
    method: String,
    path: String,
    query: String,
    has_origin: bool,
}

fn parse_http_request(raw: &str) -> Option<ParsedRequest> {
    let mut lines = raw.lines();
    let request_line = lines.next()?.trim();
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_ascii_uppercase();
    let target = parts.next()?;
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.to_string(), String::new()),
    };

    let mut has_origin = false;
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, _)) = trimmed.split_once(':') {
            if name.trim().eq_ignore_ascii_case("origin") {
                has_origin = true;
            }
        }
    }

    Some(ParsedRequest {
        method,
        path,
        query,
        has_origin,
    })
}

fn query_flag(query: &str, key: &str, default: bool) -> bool {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return !matches!(v, "0" | "false" | "no");
            }
        } else if pair == key {
            return true;
        }
    }
    default
}

fn route_request(req: &ParsedRequest) -> Result<WebhookCommand, WebhookResponse> {
    if req.method != "GET" && req.has_origin {
        return Err(WebhookResponse::error_json(
            403,
            "Cross-origin requests are not allowed",
        ));
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/health") => Ok(WebhookCommand::Health),
        ("GET", "/status") => Ok(WebhookCommand::Status),
        ("POST", "/trigger") => Ok(WebhookCommand::Trigger {
            auto_fill: query_flag(&req.query, "auto", false),
            auto_replay: query_flag(&req.query, "replay", true),
        }),
        ("POST", "/auto") => Ok(WebhookCommand::AutoFill),
        ("POST", "/replay") => Ok(WebhookCommand::Replay),
        ("POST", "/clear") => Ok(WebhookCommand::Clear),
        ("GET", "/trigger" | "/auto" | "/replay" | "/clear") => Err(WebhookResponse::error_json(
            405,
            "Use POST for action endpoints",
        )),
        _ => Err(WebhookResponse::error_json(404, "Endpoint not found")),
    }
}

fn status_reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    }
}

fn handle_client(mut stream: TcpStream, handler: &WebhookHandler) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));

    let mut buf = [0u8; MAX_REQUEST_BYTES];
    let n = match stream.read(&mut buf) {
        Ok(0) | Err(_) => return,
        Ok(n) => n,
    };

    let raw = String::from_utf8_lossy(&buf[..n]);
    let response = match parse_http_request(&raw) {
        Some(req) => match route_request(&req) {
            Ok(cmd) => handler(cmd),
            Err(err_resp) => err_resp,
        },
        None => WebhookResponse::error_json(400, "Malformed HTTP request"),
    };

    let reason = status_reason(response.status_code);
    let reply = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        response.status_code,
        reason,
        response.body.len(),
        response.body
    );
    let _ = stream.write_all(reply.as_bytes());
    let _ = stream.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send_raw(port: u16, request: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout");
        stream.write_all(request.as_bytes()).expect("write");
        let mut out = String::new();
        stream.read_to_string(&mut out).expect("read");
        out
    }

    #[test]
    fn parses_request_and_routes_commands_with_csrf_guard() {
        let req = parse_http_request(
            "POST /trigger?auto=1&replay=0 HTTP/1.1\r\nHost: 127.0.0.1:47821\r\n\r\n",
        )
        .expect("parse");
        assert_eq!(
            route_request(&req).expect("route"),
            WebhookCommand::Trigger {
                auto_fill: true,
                auto_replay: false,
            }
        );

        let csrf = parse_http_request(
            "POST /trigger HTTP/1.1\r\nHost: 127.0.0.1:47821\r\nOrigin: https://evil.example\r\n\r\n",
        )
        .expect("parse csrf");
        let err = route_request(&csrf).expect_err("must reject origin");
        assert_eq!(err.status_code, 403);
    }

    #[test]
    fn live_loopback_server_handles_health_trigger_and_shutdown() {
        let handler: WebhookHandler = Arc::new(|cmd| match cmd {
            WebhookCommand::Health => WebhookResponse::ok_json("{\"ok\":true}".to_string()),
            WebhookCommand::Trigger {
                auto_fill,
                auto_replay,
            } => WebhookResponse::ok_json(format!(
                "{{\"ok\":true,\"auto\":{},\"replay\":{}}}",
                auto_fill, auto_replay
            )),
            _ => WebhookResponse::error_json(404, "unused"),
        });

        let mut server = WebhookServer::start(0, handler).expect("start server");
        let port = server.port();

        let health = send_raw(port, "GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        assert!(health.starts_with("HTTP/1.1 200 OK"));
        assert!(health.ends_with("{\"ok\":true}"));

        let trigger = send_raw(
            port,
            "POST /trigger?auto=1 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        );
        assert!(trigger.starts_with("HTTP/1.1 200 OK"));
        assert!(trigger.contains("\"auto\":true"));

        let rejected = send_raw(
            port,
            "POST /trigger HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://example.com\r\n\r\n",
        );
        assert!(rejected.starts_with("HTTP/1.1 403 Forbidden"));

        server.stop();
    }
}
