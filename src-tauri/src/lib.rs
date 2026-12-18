mod models;
mod physics;
mod platform;
mod settings;
mod tray;
mod window_tracker;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::models::{
    AppLanguage, AppSettings, FramePayload, GravityPreset, PlaceableKind, TriggerHotkey, UiStatus,
    WindowMotionMode,
};
use crate::physics::PhysicsWorld;
use crate::platform::{
    create_platform_provider, detect_system_theme, DisplayBounds, ModifierState,
    PlatformWindowProvider, SystemTheme,
};
use crate::settings::{load_settings_from_path, save_settings_to_path, settings_path};
use crate::tray::{setup_tray, TrayAnimState, TrayIconFrames};
use crate::window_tracker::WindowTracker;

struct EngineState {
    settings: AppSettings,
    settings_file: Option<PathBuf>,
    physics: PhysicsWorld,
    tracker: WindowTracker,
    display: DisplayBounds,
    window_count: usize,
    modifiers: ModifierState,
    placement_direction: i8,
}

impl EngineState {
    fn new(display: DisplayBounds) -> Self {
        Self {
            settings: AppSettings::default(),
            settings_file: None,
            physics: PhysicsWorld::new(),
            tracker: WindowTracker::new(),
            display,
            window_count: 0,
            modifiers: ModifierState::default(),
            placement_direction: 1,
        }
    }

    fn apply_loaded_settings(&mut self, settings: AppSettings, path: PathBuf) {
        self.physics.set_gravity(settings.gravity);
        self.physics.set_window_motion_mode(settings.window_motion);
        self.settings = settings;
        self.settings_file = Some(path);
    }

    fn settings_snapshot_for_disk(&self) -> Option<(PathBuf, AppSettings)> {
        self.settings_file
            .as_ref()
            .map(|path| (path.clone(), self.settings.clone()))
    }

    fn is_interactive(&self) -> bool {
        self.settings.placement_mode || self.settings.trigger_hotkey.is_triggered(self.modifiers)
    }

    fn is_erase_mode(&self) -> bool {
        self.is_interactive() && self.settings.trigger_hotkey.is_erase_held(self.modifiers)
    }

    fn ui_status(&self) -> UiStatus {
        UiStatus {
            settings: self.settings.clone(),
            domino_count: self.physics.domino_count(),
            active_simulation: self.physics.is_simulation_active(),
            can_replay: self.physics.can_replay(),
            window_count: self.window_count,
            placement_direction: self.placement_direction,
        }
    }
}

struct SharedState {
    engine: Arc<Mutex<EngineState>>,
}

fn lock_engine(engine: &Mutex<EngineState>) -> std::sync::MutexGuard<'_, EngineState> {
    engine
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn persist_settings_snapshot(snapshot: Option<(PathBuf, AppSettings)>) {
    if let Some((path, settings)) = snapshot {
        if let Err(err) = save_settings_to_path(&path, &settings) {
            eprintln!("winmino: failed to save settings to {:?}: {}", path, err);
        }
    }
}

fn emit_status(app: &AppHandle, status: &UiStatus) {
    let _ = app.emit("winmino:status", status);
}

pub(crate) fn resolve_system_theme(app: &AppHandle) -> SystemTheme {
    if let Some(theme) = detect_system_theme() {
        return theme;
    }
    if let Some(win) = app
        .get_webview_window("popover")
        .or_else(|| app.get_webview_window("overlay"))
    {
        if matches!(win.theme(), Ok(tauri::Theme::Dark)) {
            return SystemTheme::Dark;
        }
    }
    SystemTheme::Light
}

pub(crate) fn emit_theme(app: &AppHandle, theme: SystemTheme) {
    let _ = app.emit("winmino:theme", theme.as_str());
}

fn system_theme_from_tauri(theme: tauri::Theme) -> SystemTheme {
    match theme {
        tauri::Theme::Dark => SystemTheme::Dark,
        _ => SystemTheme::Light,
    }
}

#[tauri::command]
fn get_system_theme(app: AppHandle) -> &'static str {
    resolve_system_theme(&app).as_str()
}

#[tauri::command]
fn get_status(state: State<'_, SharedState>) -> UiStatus {
    let guard = lock_engine(&state.engine);
    guard.ui_status()
}

#[tauri::command]
fn place_domino(app: AppHandle, state: State<'_, SharedState>, x: f32, y: f32) -> bool {
    let (placed, status) = {
        let mut guard = lock_engine(&state.engine);
        let kind = guard.settings.selected_kind;
        let direction = guard.placement_direction;
        let placed = guard.physics.place_item(x, y, kind, direction);
        (placed, guard.ui_status())
    };
    if placed {
        emit_status(&app, &status);
    }
    placed
}

#[tauri::command]
fn push_at(app: AppHandle, state: State<'_, SharedState>, x: f32, y: f32, dir_x: f32) -> bool {
    let (pushed, status) = {
        let mut guard = lock_engine(&state.engine);
        let pushed = guard.physics.push_at(x, y, dir_x);
        (pushed, guard.ui_status())
    };
    if pushed {
        emit_status(&app, &status);
    }
    pushed
}

#[tauri::command]
fn erase_at(app: AppHandle, state: State<'_, SharedState>, x: f32, y: f32) -> usize {
    let (removed, status) = {
        let mut guard = lock_engine(&state.engine);
        let removed = guard.physics.erase_at(x, y, 28.0);
        (removed, guard.ui_status())
    };
    if removed > 0 {
        emit_status(&app, &status);
    }
    removed
}

#[tauri::command]
fn knock_first(app: AppHandle, state: State<'_, SharedState>) -> bool {
    let (knocked, status) = {
        let mut guard = lock_engine(&state.engine);
        let knocked = guard.physics.knock_first();
        (knocked, guard.ui_status())
    };
    if knocked {
        emit_status(&app, &status);
    }
    knocked
}

#[tauri::command]
fn replay(app: AppHandle, state: State<'_, SharedState>) -> bool {
    let (ok, status) = {
        let mut guard = lock_engine(&state.engine);
        let ok = guard.physics.replay();
        (ok, guard.ui_status())
    };
    if ok {
        emit_status(&app, &status);
    }
    ok
}

#[tauri::command]
fn clear_all(app: AppHandle, state: State<'_, SharedState>) -> UiStatus {
    let status = {
        let mut guard = lock_engine(&state.engine);
        guard.physics.clear_all();
        guard.ui_status()
    };
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_domino_kind(app: AppHandle, state: State<'_, SharedState>, kind: PlaceableKind) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.selected_kind = kind;
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn flip_placement_direction(app: AppHandle, state: State<'_, SharedState>) -> UiStatus {
    let status = {
        let mut guard = lock_engine(&state.engine);
        guard.placement_direction = if guard.placement_direction >= 0 {
            -1
        } else {
            1
        };
        guard.ui_status()
    };
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_gravity(app: AppHandle, state: State<'_, SharedState>, gravity: GravityPreset) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.gravity = gravity;
        guard.physics.set_gravity(gravity);
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_window_motion(
    app: AppHandle,
    state: State<'_, SharedState>,
    mode: WindowMotionMode,
) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.window_motion = mode;
        guard.physics.set_window_motion_mode(mode);
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_placement_mode(app: AppHandle, state: State<'_, SharedState>, enabled: bool) -> UiStatus {
    let status = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.placement_mode = enabled;
        guard.ui_status()
    };
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_sound(
    app: AppHandle,
    state: State<'_, SharedState>,
    enabled: bool,
    volume: f32,
) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.sound_enabled = enabled;
        if volume.is_finite() {
            guard.settings.sound_volume = volume.clamp(0.0, 1.0);
        }
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_show_guides(app: AppHandle, state: State<'_, SharedState>, show: bool) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.show_window_guides = show;
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_trigger_hotkey(
    app: AppHandle,
    state: State<'_, SharedState>,
    hotkey: TriggerHotkey,
) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.trigger_hotkey = hotkey;
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

#[tauri::command]
fn set_language(app: AppHandle, state: State<'_, SharedState>, language: AppLanguage) -> UiStatus {
    let (status, disk_snapshot) = {
        let mut guard = lock_engine(&state.engine);
        guard.settings.language = language;
        (guard.ui_status(), guard.settings_snapshot_for_disk())
    };
    persist_settings_snapshot(disk_snapshot);
    emit_status(&app, &status);
    status
}

fn updater_pubkey_configured(
    plugins: &std::collections::HashMap<String, serde_json::Value>,
) -> bool {
    plugins
        .get("updater")
        .and_then(|v| v.get("pubkey"))
        .and_then(|v| v.as_str())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
}

#[tauri::command]
fn is_updater_configured(app: AppHandle) -> bool {
    updater_pubkey_configured(&app.config().plugins.0)
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn configure_overlay_window(app: &AppHandle, display: DisplayBounds) {
    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.set_position(LogicalPosition::new(display.x as f64, display.y as f64));
        let _ = overlay.set_size(LogicalSize::new(
            display.width as f64,
            display.height as f64,
        ));
        let _ = overlay.set_always_on_top(true);
        let _ = overlay.set_visible_on_all_workspaces(true);
        let _ = overlay.set_ignore_cursor_events(true);
        let _ = overlay.set_shadow(false);
    }
}

fn register_shortcuts(app: &AppHandle, engine: Arc<Mutex<EngineState>>) {
    let toggle_shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyD);
    let replay_shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyR);
    let clear_shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyC);

    let gs = app.global_shortcut();

    {
        let engine_ref = Arc::clone(&engine);
        let _ = gs.on_shortcut(toggle_shortcut, move |app_handle, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                let status = {
                    let mut guard = lock_engine(&engine_ref);
                    guard.settings.placement_mode = !guard.settings.placement_mode;
                    guard.ui_status()
                };
                emit_status(app_handle, &status);
            }
        });
    }

    {
        let engine_ref = Arc::clone(&engine);
        let _ = gs.on_shortcut(replay_shortcut, move |app_handle, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                let status = {
                    let mut guard = lock_engine(&engine_ref);
                    guard.physics.replay();
                    guard.ui_status()
                };
                emit_status(app_handle, &status);
            }
        });
    }

    {
        let engine_ref = Arc::clone(&engine);
        let _ = gs.on_shortcut(clear_shortcut, move |app_handle, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                let status = {
                    let mut guard = lock_engine(&engine_ref);
                    guard.physics.clear_all();
                    guard.ui_status()
                };
                emit_status(app_handle, &status);
            }
        });
    }
}

fn spawn_simulation_loop(
    app: AppHandle,
    engine: Arc<Mutex<EngineState>>,
    provider: Box<dyn PlatformWindowProvider>,
    tray_frames: TrayIconFrames,
) {
    let self_pid = std::process::id();

    std::thread::spawn(move || {
        let mut last_tick = Instant::now();
        let mut last_window_poll = Instant::now() - Duration::from_secs(1);
        let mut last_theme_poll = Instant::now() - Duration::from_secs(1);
        let mut last_tray_anim = Instant::now();
        let mut last_interactive = false;
        let mut last_tray_state = TrayAnimState::Idle;
        let mut last_system_theme = detect_system_theme();
        let mut falling_frame: usize = 0;
        let mut sent_empty_idle = false;

        loop {
            let now = Instant::now();
            let dt = (now - last_tick).as_secs_f32().clamp(1.0 / 240.0, 0.05);
            last_tick = now;

            if now.duration_since(last_theme_poll) >= Duration::from_millis(500) {
                last_theme_poll = now;
                if let Some(current_theme) = detect_system_theme() {
                    if last_system_theme != Some(current_theme) {
                        last_system_theme = Some(current_theme);
                        emit_theme(&app, current_theme);
                    }
                }
            }

            let mods = provider.modifier_state();

            let (interactive, should_poll_windows, has_dominoes) = {
                let mut guard = lock_engine(&engine);
                guard.modifiers = mods;
                let interactive = guard.is_interactive();
                let has_dominoes = guard.physics.domino_count() > 0;
                let poll_interval = if interactive || has_dominoes {
                    Duration::from_millis(50)
                } else {
                    Duration::from_millis(400)
                };
                let should_poll = now.duration_since(last_window_poll) >= poll_interval;
                (interactive, should_poll, has_dominoes)
            };

            let polled_windows = if should_poll_windows && (interactive || has_dominoes) {
                let display = provider.primary_display_bounds();
                let windows = provider.list_visible_windows(self_pid);
                let poll_dt = now
                    .duration_since(last_window_poll)
                    .as_secs_f32()
                    .max(0.016);
                last_window_poll = now;
                Some((display, windows, poll_dt))
            } else {
                None
            };

            let (payload, tray_state, current_interactive) = {
                let mut guard = lock_engine(&engine);
                if let Some((display, windows, poll_dt)) = polled_windows {
                    guard.display = display;
                    let tracked = guard.tracker.update(&windows, display, poll_dt);
                    guard.window_count = tracked.window_count;
                    guard.physics.sync_ledges(tracked.ledges, &tracked.deltas);
                }

                let clacks = if guard.physics.domino_count() > 0 {
                    guard.physics.step(dt)
                } else {
                    Vec::new()
                };

                let current_interactive = guard.is_interactive();
                let active_sim = guard.physics.is_simulation_active();
                let desired_tray = if active_sim {
                    if now.duration_since(last_tray_anim) >= Duration::from_millis(120) {
                        falling_frame = (falling_frame + 1) % 4;
                        last_tray_anim = now;
                    }
                    TrayAnimState::Falling(falling_frame)
                } else if current_interactive {
                    TrayAnimState::Placement
                } else {
                    TrayAnimState::Idle
                };

                let payload = FramePayload {
                    dominoes: guard.physics.render_states(),
                    ledges: guard.physics.ledges().to_vec(),
                    clacks,
                    interactive: current_interactive,
                    erase_mode: guard.is_erase_mode(),
                    active_simulation: active_sim,
                    selected_kind: guard.settings.selected_kind,
                    can_replay: guard.physics.can_replay(),
                    domino_count: guard.physics.domino_count(),
                    show_window_guides: guard.settings.show_window_guides,
                    sound_enabled: guard.settings.sound_enabled,
                    sound_volume: guard.settings.sound_volume,
                    trigger_hotkey: guard.settings.trigger_hotkey,
                    gravity: guard.settings.gravity,
                    placement_direction: guard.placement_direction,
                    language: guard.settings.language,
                };

                (payload, desired_tray, current_interactive)
            };

            if current_interactive != last_interactive {
                if let Some(overlay) = app.get_webview_window("overlay") {
                    let _ = overlay.set_ignore_cursor_events(!current_interactive);
                }
                last_interactive = current_interactive;
            }

            if tray_state != last_tray_state {
                if let Some(tray) = app.tray_by_id("winmino-tray") {
                    #[cfg(target_os = "macos")]
                    let _ = tray.set_icon_templated(Some(tray_frames.image_for(tray_state)));
                    #[cfg(not(target_os = "macos"))]
                    let _ = tray.set_icon(Some(tray_frames.image_for(tray_state)));
                }
                last_tray_state = tray_state;
            }

            if payload.domino_count > 0 || payload.interactive {
                let _ = app.emit_to("overlay", "winmino:frame", &payload);
                sent_empty_idle = false;
                std::thread::sleep(Duration::from_millis(16));
            } else {
                if !sent_empty_idle {
                    let _ = app.emit_to("overlay", "winmino:frame", &payload);
                    sent_empty_idle = true;
                }
                std::thread::sleep(Duration::from_millis(80));
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let provider = create_platform_provider();
    let initial_display = provider.primary_display_bounds();
    let mut initial_engine = EngineState::new(initial_display);
    let initial_windows = provider.list_visible_windows(std::process::id());
    let initial_tracked =
        initial_engine
            .tracker
            .update(&initial_windows, initial_display, 1.0 / 60.0);
    initial_engine.window_count = initial_tracked.window_count;
    initial_engine
        .physics
        .sync_ledges(initial_tracked.ledges, &initial_tracked.deltas);
    let engine = Arc::new(Mutex::new(initial_engine));

    let engine_for_setup = Arc::clone(&engine);

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(SharedState {
            engine: Arc::clone(&engine),
        })
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }

            let app_handle = app.handle().clone();
            if let Some(path) = settings_path(&app_handle) {
                let loaded = load_settings_from_path(&path);
                let mut guard = lock_engine(&engine_for_setup);
                guard.apply_loaded_settings(loaded, path);
            }
            configure_overlay_window(&app_handle, initial_display);

            let tray_frames = TrayIconFrames::generate();
            setup_tray(&app_handle, &tray_frames)?;

            register_shortcuts(&app_handle, Arc::clone(&engine_for_setup));

            // Auto-hide popover when clicking outside (RunCat behavior) and sync OS theme changes
            if let Some(popover) = app.get_webview_window("popover") {
                let pop_clone = popover.clone();
                let theme_app = app_handle.clone();
                popover.on_window_event(move |event| match event {
                    WindowEvent::Focused(false) => {
                        let _ = pop_clone.hide();
                    }
                    WindowEvent::ThemeChanged(theme) => {
                        let resolved = detect_system_theme()
                            .unwrap_or_else(|| system_theme_from_tauri(*theme));
                        emit_theme(&theme_app, resolved);
                    }
                    _ => {}
                });
            }

            if let Some(overlay) = app.get_webview_window("overlay") {
                let theme_app = app_handle.clone();
                overlay.on_window_event(move |event| {
                    if let WindowEvent::ThemeChanged(theme) = event {
                        let resolved = detect_system_theme()
                            .unwrap_or_else(|| system_theme_from_tauri(*theme));
                        emit_theme(&theme_app, resolved);
                    }
                });
            }

            spawn_simulation_loop(app_handle, engine_for_setup, provider, tray_frames);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            place_domino,
            push_at,
            erase_at,
            knock_first,
            replay,
            clear_all,
            set_domino_kind,
            flip_placement_direction,
            set_gravity,
            set_window_motion,
            set_placement_mode,
            set_sound,
            set_show_guides,
            set_trigger_hotkey,
            set_language,
            get_system_theme,
            is_updater_configured,
            quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Winmino");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn updater_pubkey_configured_detects_missing_or_blank_keys() {
        let empty: HashMap<String, serde_json::Value> = HashMap::new();
        assert!(!updater_pubkey_configured(&empty));

        let mut blank = HashMap::new();
        blank.insert(
            "updater".to_string(),
            serde_json::json!({ "pubkey": "   " }),
        );
        assert!(!updater_pubkey_configured(&blank));

        let mut configured = HashMap::new();
        configured.insert(
            "updater".to_string(),
            serde_json::json!({ "pubkey": "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWdu" }),
        );
        assert!(updater_pubkey_configured(&configured));
    }
}
