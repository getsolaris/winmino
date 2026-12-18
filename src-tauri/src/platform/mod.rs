#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowRect {
    pub id: u32,
    pub pid: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub layer: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModifierState {
    pub control_held: bool,
    pub option_held: bool,
    pub shift_held: bool,
    pub command_held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemTheme {
    Light,
    Dark,
}

impl SystemTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            SystemTheme::Light => "light",
            SystemTheme::Dark => "dark",
        }
    }
}

pub fn detect_system_theme() -> Option<SystemTheme> {
    #[cfg(target_os = "macos")]
    {
        macos::detect_system_theme()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

pub trait PlatformWindowProvider: Send + Sync {
    fn list_visible_windows(&self, exclude_pid: u32) -> Vec<WindowRect>;
    fn primary_display_bounds(&self) -> DisplayBounds;
    fn modifier_state(&self) -> ModifierState;
}

pub fn create_platform_provider() -> Box<dyn PlatformWindowProvider> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsWindowProvider::new())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsWindowProvider::new())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Box::new(FallbackWindowProvider)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
struct FallbackWindowProvider;

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
impl PlatformWindowProvider for FallbackWindowProvider {
    fn list_visible_windows(&self, _exclude_pid: u32) -> Vec<WindowRect> {
        Vec::new()
    }

    fn primary_display_bounds(&self) -> DisplayBounds {
        DisplayBounds {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        }
    }

    fn modifier_state(&self) -> ModifierState {
        ModifierState::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_theme_string_values_match_ipc_contract() {
        assert_eq!(SystemTheme::Light.as_str(), "light");
        assert_eq!(SystemTheme::Dark.as_str(), "dark");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_detect_system_theme_returns_value() {
        assert!(detect_system_theme().is_some());
    }
}
