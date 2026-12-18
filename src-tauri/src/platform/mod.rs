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

#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub fn union_display_bounds(rects: &[DisplayBounds]) -> Option<DisplayBounds> {
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for r in rects {
        if !r.x.is_finite()
            || !r.y.is_finite()
            || !r.width.is_finite()
            || !r.height.is_finite()
            || r.width <= 0.0
            || r.height <= 0.0
        {
            continue;
        }
        min_x = min_x.min(r.x);
        min_y = min_y.min(r.y);
        max_x = max_x.max(r.x + r.width);
        max_y = max_y.max(r.y + r.height);
    }

    if !min_x.is_finite() || max_x <= min_x || max_y <= min_y {
        return None;
    }

    Some(DisplayBounds {
        x: min_x,
        y: min_y,
        width: (max_x - min_x).max(800.0),
        height: (max_y - min_y).max(600.0),
    })
}

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
pub fn scale_physical_bounds(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    scale_factor: f32,
) -> (f32, f32, f32, f32) {
    let scale = if scale_factor.is_finite() && scale_factor > 0.25 {
        scale_factor
    } else {
        1.0
    };
    let x = left as f32 / scale;
    let y = top as f32 / scale;
    let width = (right - left).max(0) as f32 / scale;
    let height = (bottom - top).max(0) as f32 / scale;
    (x, y, width, height)
}

pub trait PlatformWindowProvider: Send + Sync {
    fn list_visible_windows(&self, exclude_pid: u32) -> Vec<WindowRect>;
    /// Returns the union bounds covering all active displays (or primary display fallback).
    fn primary_display_bounds(&self) -> DisplayBounds;
    fn modifier_state(&self) -> ModifierState;
    /// Returns true while the direction-flip key (`R`) is physically held, even when unfocused.
    fn is_flip_key_held(&self) -> bool {
        false
    }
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

    #[test]
    fn union_display_bounds_spans_negative_and_stacked_monitors() {
        let primary = DisplayBounds {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let left_external = DisplayBounds {
            x: -1920.0,
            y: -180.0,
            width: 1920.0,
            height: 1080.0,
        };
        let combined = union_display_bounds(&[primary, left_external]).expect("union");
        assert_eq!(combined.x, -1920.0);
        assert_eq!(combined.y, -180.0);
        assert_eq!(combined.width, 3360.0);
        assert_eq!(combined.height, 1080.0);
    }

    #[test]
    fn scale_physical_bounds_converts_hidpi_pixels_to_logical() {
        let (x, y, w, h) = scale_physical_bounds(-1920, 150, 0, 1350, 1.5);
        assert!((x - (-1280.0)).abs() < 0.01);
        assert!((y - 100.0).abs() < 0.01);
        assert!((w - 1280.0).abs() < 0.01);
        assert!((h - 800.0).abs() < 0.01);

        // Guard against invalid scale factors
        let (_, _, fallback_w, _) = scale_physical_bounds(0, 0, 1000, 500, 0.0);
        assert!((fallback_w - 1000.0).abs() < 0.01);
    }
}
