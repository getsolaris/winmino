use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, PhysicalPosition, Rect};

const ICON_SIZE: u32 = 44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAnimState {
    Idle,
    Placement,
    Falling(usize),
}

pub struct TrayIconFrames {
    idle: Vec<u8>,
    placement: Vec<u8>,
    falling: [Vec<u8>; 4],
}

impl TrayIconFrames {
    pub fn generate() -> Self {
        Self {
            idle: render_domino_icon(0.0, 0.0, false),
            placement: render_domino_icon(0.0, 0.0, true),
            falling: [
                render_domino_icon(0.22, 0.0, false),
                render_domino_icon(0.55, 0.14, false),
                render_domino_icon(0.95, 0.48, false),
                render_domino_icon(1.25, 0.92, false),
            ],
        }
    }

    pub fn image_for(&self, state: TrayAnimState) -> Image<'static> {
        let bytes = match state {
            TrayAnimState::Idle => self.idle.clone(),
            TrayAnimState::Placement => self.placement.clone(),
            TrayAnimState::Falling(idx) => self.falling[idx % self.falling.len()].clone(),
        };
        Image::new_owned(bytes, ICON_SIZE, ICON_SIZE)
    }
}

/// Renders a crisp 44x44 monochrome alpha-masked template icon (for macOS Retina menubar).
fn render_domino_icon(left_angle: f32, right_angle: f32, placement_badge: bool) -> Vec<u8> {
    let mut buf = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];

    // Draw two dominoes pivoting from their bottom-center base
    draw_rotated_domino(&mut buf, 14.0, 36.0, 9.0, 26.0, left_angle);
    draw_rotated_domino(&mut buf, 28.0, 36.0, 9.0, 26.0, right_angle);

    // Subtle ground baseline
    for y in 36..39 {
        for x in 6..38 {
            set_pixel(&mut buf, x, y, 220);
        }
    }

    // Small '+' indicator in top-right corner during placement mode
    if placement_badge {
        for x in 32..41 {
            set_pixel(&mut buf, x, 10, 255);
            set_pixel(&mut buf, x, 11, 255);
        }
        for y in 6..15 {
            set_pixel(&mut buf, 36, y, 255);
            set_pixel(&mut buf, 37, y, 255);
        }
    }

    buf
}

fn draw_rotated_domino(
    buf: &mut [u8],
    pivot_x: f32,
    pivot_y: f32,
    width: f32,
    height: f32,
    angle: f32,
) {
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let hw = width * 0.5;

    for py in 0..ICON_SIZE {
        for px in 0..ICON_SIZE {
            let dx = (px as f32 + 0.5) - pivot_x;
            let dy = (py as f32 + 0.5) - pivot_y;

            // Rotate into domino local space where (0, 0) is bottom-center and y goes up to -height
            let lx = dx * cos_a + dy * sin_a;
            let ly = -dx * sin_a + dy * cos_a;

            if lx.abs() <= hw && ly <= 0.0 && ly >= -height {
                // Carve out a tiny divider notch + two pips for domino charm
                let is_divider = (ly + height * 0.5).abs() < 1.1 && lx.abs() < hw - 1.5;
                let top_pip = (lx * lx + (ly + height * 0.74).powi(2)) < 2.2;
                let bot_pip = (lx * lx + (ly + height * 0.26).powi(2)) < 2.2;
                if !is_divider && !top_pip && !bot_pip {
                    set_pixel(buf, px, py, 255);
                }
            }
        }
    }
}

#[inline]
fn set_pixel(buf: &mut [u8], x: u32, y: u32, alpha: u8) {
    if x >= ICON_SIZE || y >= ICON_SIZE {
        return;
    }
    let idx = ((y * ICON_SIZE + x) * 4) as usize;
    buf[idx] = 0;
    buf[idx + 1] = 0;
    buf[idx + 2] = 0;
    buf[idx + 3] = buf[idx + 3].max(alpha);
}

pub fn setup_tray(app: &AppHandle, frames: &TrayIconFrames) -> tauri::Result<TrayIcon> {
    let icon = frames.image_for(TrayAnimState::Idle);
    let builder =
        TrayIconBuilder::with_id("winmino-tray").tooltip("Winmino — Desktop Window Dominoes");

    #[cfg(target_os = "macos")]
    let builder = builder.icon_templated(icon);

    #[cfg(not(target_os = "macos"))]
    let builder = builder.icon(icon);

    builder
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                toggle_popover(tray.app_handle(), rect);
            }
        })
        .build(app)
}

fn toggle_popover(app: &AppHandle, tray_rect: Rect) {
    let Some(popover) = app.get_webview_window("popover") else {
        return;
    };

    if popover.is_visible().unwrap_or(false) {
        let _ = popover.hide();
        return;
    }

    let scale = popover.scale_factor().unwrap_or(1.0);
    let pop_width = popover
        .outer_size()
        .map(|s| s.width as f64)
        .unwrap_or(310.0 * scale);

    let (tray_x, tray_y, tray_w, tray_h) = match (tray_rect.position, tray_rect.size) {
        (tauri::Position::Physical(pos), tauri::Size::Physical(size)) => (
            pos.x as f64,
            pos.y as f64,
            size.width as f64,
            size.height as f64,
        ),
        (tauri::Position::Logical(pos), tauri::Size::Logical(size)) => (
            pos.x * scale,
            pos.y * scale,
            size.width * scale,
            size.height * scale,
        ),
        (tauri::Position::Physical(pos), tauri::Size::Logical(size)) => (
            pos.x as f64,
            pos.y as f64,
            size.width * scale,
            size.height * scale,
        ),
        (tauri::Position::Logical(pos), tauri::Size::Physical(size)) => (
            pos.x * scale,
            pos.y * scale,
            size.width as f64,
            size.height as f64,
        ),
    };

    let target_x = (tray_x + tray_w * 0.5 - pop_width * 0.5).max(8.0);
    let target_y = tray_y + tray_h + (6.0 * scale);

    let theme = crate::resolve_system_theme(app);
    crate::emit_theme(app, theme);

    let _ = popover.set_position(PhysicalPosition::new(target_x as i32, target_y as i32));
    let _ = popover.show();
    let _ = popover.set_focus();
}
