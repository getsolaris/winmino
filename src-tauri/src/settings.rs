use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::models::{AppSettings, DEFAULT_WEBHOOK_PORT};

pub fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join("settings.json"))
}

fn sanitize_volume(volume: f32) -> f32 {
    if volume.is_finite() {
        volume.clamp(0.0, 1.0)
    } else {
        AppSettings::default().sound_volume
    }
}

fn sanitize_port(port: u16) -> u16 {
    if port < 1024 {
        DEFAULT_WEBHOOK_PORT
    } else {
        port
    }
}

pub fn load_settings_from_path(path: &Path) -> AppSettings {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    let mut settings = serde_json::from_str::<AppSettings>(&raw).unwrap_or_default();
    // Never start in locked placement mode on app launch so cursor pass-through works immediately.
    settings.placement_mode = false;
    settings.sound_volume = sanitize_volume(settings.sound_volume);
    settings.webhook_port = sanitize_port(settings.webhook_port);
    settings
}

pub fn save_settings_to_path(path: &Path, settings: &AppSettings) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut persisted = settings.clone();
    persisted.placement_mode = false;
    persisted.sound_volume = sanitize_volume(persisted.sound_volume);
    persisted.webhook_port = sanitize_port(persisted.webhook_port);

    let json = serde_json::to_string_pretty(&persisted)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json)?;
    #[cfg(target_os = "windows")]
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{
        AppLanguage, GravityPreset, PlaceableKind, SoundMode, TriggerHotkey, WindowMotionMode,
    };
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_settings_path(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "winmino_test_{}_{}_{}",
                tag,
                std::process::id(),
                nanos
            ))
            .join("settings.json")
    }

    #[test]
    fn round_trip_persists_settings_and_resets_placement_mode() {
        let path = temp_settings_path("round_trip");
        let original = AppSettings {
            selected_kind: PlaceableKind::HeavySteel,
            gravity: GravityPreset::Moon,
            window_motion: WindowMotionMode::Inertia,
            sound_enabled: false,
            sound_volume: 0.42,
            sound_mode: SoundMode::Musical,
            placement_mode: true,
            show_window_guides: false,
            auto_slow_mo: false,
            webhook_enabled: false,
            webhook_port: 47900,
            trigger_hotkey: TriggerHotkey::CommandOption,
            language: AppLanguage::Ko,
        };

        save_settings_to_path(&path, &original).expect("save settings");
        let loaded = load_settings_from_path(&path);

        assert_eq!(loaded.selected_kind, PlaceableKind::HeavySteel);
        assert_eq!(loaded.gravity, GravityPreset::Moon);
        assert_eq!(loaded.window_motion, WindowMotionMode::Inertia);
        assert!(!loaded.sound_enabled);
        assert!((loaded.sound_volume - 0.42).abs() < 0.001);
        assert_eq!(loaded.sound_mode, SoundMode::Musical);
        assert!(!loaded.placement_mode);
        assert!(!loaded.show_window_guides);
        assert!(!loaded.auto_slow_mo);
        assert!(!loaded.webhook_enabled);
        assert_eq!(loaded.webhook_port, 47900);
        assert_eq!(loaded.trigger_hotkey, TriggerHotkey::CommandOption);
        assert_eq!(loaded.language, AppLanguage::Ko);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn missing_file_returns_defaults() {
        let path = temp_settings_path("missing");
        let loaded = load_settings_from_path(&path);
        assert_eq!(loaded.trigger_hotkey, TriggerHotkey::ControlOption);
        assert_eq!(loaded.language, AppLanguage::En);
        assert!(loaded.sound_enabled);
    }

    #[test]
    fn legacy_json_without_trigger_hotkey_defaults_to_control_option() {
        let path = temp_settings_path("legacy");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{
              "selected_kind": "light_neon",
              "gravity": "slow_mo",
              "window_motion": "attach",
              "sound_enabled": true,
              "sound_volume": 0.9,
              "placement_mode": true,
              "show_window_guides": true
            }"#,
        )
        .unwrap();

        let loaded = load_settings_from_path(&path);
        assert_eq!(loaded.selected_kind, PlaceableKind::LightNeon);
        assert_eq!(loaded.gravity, GravityPreset::SlowMo);
        assert_eq!(loaded.trigger_hotkey, TriggerHotkey::ControlOption);
        assert_eq!(loaded.language, AppLanguage::En);
        assert!(!loaded.placement_mode);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn corrupt_json_falls_back_to_defaults() {
        let path = temp_settings_path("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not valid json").unwrap();

        let loaded = load_settings_from_path(&path);
        assert_eq!(loaded.trigger_hotkey, TriggerHotkey::ControlOption);
        assert_eq!(loaded.selected_kind, PlaceableKind::Classic);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
