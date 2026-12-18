use serde::{Deserialize, Serialize};

use crate::platform::ModifierState;

pub const PIXELS_PER_METER: f32 = 60.0;
pub const DEFAULT_WEBHOOK_PORT: u16 = 47821;
pub const COURSE_SCHEMA_VERSION: u32 = 1;
pub const MAX_COURSE_ITEMS: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DominoKind {
    Classic,
    HeavySteel,
    LightNeon,
}

#[derive(Debug, Clone, Copy)]
pub struct DominoSpec {
    pub width_px: f32,
    pub height_px: f32,
    pub density: f32,
    pub friction: f32,
    pub restitution: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub auto_spacing_px: f32,
    pub push_impulse: f32,
}

impl DominoKind {
    pub fn spec(self) -> DominoSpec {
        match self {
            DominoKind::Classic => DominoSpec {
                width_px: 11.0,
                height_px: 46.0,
                density: 1.4,
                friction: 0.65,
                restitution: 0.12,
                auto_spacing_px: 24.0,
                push_impulse: 0.68,
            },
            DominoKind::HeavySteel => DominoSpec {
                width_px: 14.0,
                height_px: 54.0,
                density: 3.6,
                friction: 0.72,
                restitution: 0.08,
                auto_spacing_px: 28.0,
                push_impulse: 2.15,
            },
            DominoKind::LightNeon => DominoSpec {
                width_px: 9.0,
                height_px: 40.0,
                density: 0.78,
                friction: 0.56,
                restitution: 0.24,
                auto_spacing_px: 21.0,
                push_impulse: 0.34,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlaceableKind {
    #[default]
    Classic,
    HeavySteel,
    LightNeon,
    Marble,
    Ramp,
    Trampoline,
    Seesaw,
    Spinner,
    Portal,
    GoalBell,
}

impl From<DominoKind> for PlaceableKind {
    fn from(kind: DominoKind) -> Self {
        match kind {
            DominoKind::Classic => PlaceableKind::Classic,
            DominoKind::HeavySteel => PlaceableKind::HeavySteel,
            DominoKind::LightNeon => PlaceableKind::LightNeon,
        }
    }
}

impl PlaceableKind {
    pub fn as_domino(self) -> Option<DominoKind> {
        match self {
            PlaceableKind::Classic => Some(DominoKind::Classic),
            PlaceableKind::HeavySteel => Some(DominoKind::HeavySteel),
            PlaceableKind::LightNeon => Some(DominoKind::LightNeon),
            PlaceableKind::Marble
            | PlaceableKind::Ramp
            | PlaceableKind::Trampoline
            | PlaceableKind::Seesaw
            | PlaceableKind::Spinner
            | PlaceableKind::Portal
            | PlaceableKind::GoalBell => None,
        }
    }

    pub fn is_dynamic(self) -> bool {
        !matches!(
            self,
            PlaceableKind::Ramp
                | PlaceableKind::Trampoline
                | PlaceableKind::Portal
                | PlaceableKind::GoalBell
        )
    }

    pub fn is_knockable(self) -> bool {
        matches!(
            self,
            PlaceableKind::Classic
                | PlaceableKind::HeavySteel
                | PlaceableKind::LightNeon
                | PlaceableKind::Marble
        )
    }

    pub fn dimensions_px(self) -> (f32, f32) {
        match self {
            PlaceableKind::Classic => {
                let s = DominoKind::Classic.spec();
                (s.width_px, s.height_px)
            }
            PlaceableKind::HeavySteel => {
                let s = DominoKind::HeavySteel.spec();
                (s.width_px, s.height_px)
            }
            PlaceableKind::LightNeon => {
                let s = DominoKind::LightNeon.spec();
                (s.width_px, s.height_px)
            }
            PlaceableKind::Marble => (24.0, 24.0),
            PlaceableKind::Ramp => (126.0, 10.0),
            PlaceableKind::Trampoline => (72.0, 14.0),
            PlaceableKind::Seesaw => (128.0, 8.0),
            PlaceableKind::Spinner => (68.0, 68.0),
            PlaceableKind::Portal => (36.0, 44.0),
            PlaceableKind::GoalBell => (34.0, 44.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GravityPreset {
    Earth,
    Moon,
    SlowMo,
}

impl GravityPreset {
    pub fn gravity_y(self) -> f32 {
        match self {
            GravityPreset::Earth => 9.81,
            GravityPreset::Moon => 2.2,
            GravityPreset::SlowMo => 9.81,
        }
    }

    pub fn time_scale(self) -> f32 {
        match self {
            GravityPreset::Earth => 1.0,
            GravityPreset::Moon => 1.0,
            GravityPreset::SlowMo => 0.35,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowMotionMode {
    Attach,
    Inertia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TriggerHotkey {
    #[default]
    ControlOption,
    OptionOnly,
    ControlShift,
    CommandOption,
    ToggleOnly,
}

impl TriggerHotkey {
    pub fn is_triggered(self, mods: ModifierState) -> bool {
        match self {
            TriggerHotkey::ControlOption => mods.control_held && mods.option_held,
            TriggerHotkey::OptionOnly => mods.option_held,
            TriggerHotkey::ControlShift => mods.control_held && mods.shift_held,
            TriggerHotkey::CommandOption => mods.command_held && mods.option_held,
            TriggerHotkey::ToggleOnly => false,
        }
    }

    /// Returns whether the erase modifier is held without colliding with the active trigger hotkey.
    /// When `ControlShift` is chosen, Option acts as the erase modifier instead of Shift.
    pub fn is_erase_held(self, mods: ModifierState) -> bool {
        match self {
            TriggerHotkey::ControlShift => mods.option_held,
            TriggerHotkey::ControlOption
            | TriggerHotkey::OptionOnly
            | TriggerHotkey::CommandOption
            | TriggerHotkey::ToggleOnly => mods.shift_held,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AppLanguage {
    #[default]
    En,
    Ko,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SoundMode {
    #[default]
    Realistic,
    Musical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub selected_kind: PlaceableKind,
    pub gravity: GravityPreset,
    pub window_motion: WindowMotionMode,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub sound_mode: SoundMode,
    pub placement_mode: bool,
    pub show_window_guides: bool,
    pub auto_slow_mo: bool,
    pub webhook_enabled: bool,
    pub webhook_port: u16,
    pub trigger_hotkey: TriggerHotkey,
    pub language: AppLanguage,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            selected_kind: PlaceableKind::Classic,
            gravity: GravityPreset::Earth,
            window_motion: WindowMotionMode::Attach,
            sound_enabled: true,
            sound_volume: 0.75,
            sound_mode: SoundMode::Realistic,
            placement_mode: false,
            show_window_guides: true,
            auto_slow_mo: true,
            webhook_enabled: true,
            webhook_port: DEFAULT_WEBHOOK_PORT,
            trigger_hotkey: TriggerHotkey::ControlOption,
            language: AppLanguage::En,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ledge {
    pub window_id: u32,
    pub x1: f32,
    pub x2: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub is_screen_floor: bool,
}

impl Ledge {
    pub fn width(&self) -> f32 {
        (self.x2 - self.x1).max(0.0)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DominoRenderState {
    pub id: u64,
    pub kind: PlaceableKind,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub width: f32,
    pub height: f32,
    pub direction: i8,
    pub sleeping: bool,
    pub bounce: f32,
    pub pair_id: Option<u8>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct RunStats {
    pub fallen_count: usize,
    pub total_dominoes: usize,
    pub chain_elapsed_secs: f32,
    pub goal_reached: bool,
    pub goal_reached_seq: u32,
    pub slowmo_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseItem {
    pub x_norm: f32,
    pub y_norm: f32,
    pub angle: f32,
    pub kind: PlaceableKind,
    pub direction: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseDocument {
    pub version: u32,
    pub gravity: GravityPreset,
    pub items: Vec<CourseItem>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ClackEvent {
    pub x: f32,
    pub y: f32,
    pub intensity: f32,
    pub kind: PlaceableKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FramePayload {
    pub dominoes: Vec<DominoRenderState>,
    pub ledges: Vec<Ledge>,
    pub clacks: Vec<ClackEvent>,
    pub interactive: bool,
    pub erase_mode: bool,
    pub active_simulation: bool,
    pub selected_kind: PlaceableKind,
    pub can_replay: bool,
    pub domino_count: usize,
    pub show_window_guides: bool,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub sound_mode: SoundMode,
    pub trigger_hotkey: TriggerHotkey,
    pub gravity: GravityPreset,
    pub placement_direction: i8,
    pub language: AppLanguage,
    pub run_stats: RunStats,
    pub display_origin_x: f32,
    pub display_origin_y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiStatus {
    pub settings: AppSettings,
    pub domino_count: usize,
    pub active_simulation: bool,
    pub can_replay: bool,
    pub window_count: usize,
    pub placement_direction: i8,
    pub webhook_active: bool,
    pub run_stats: RunStats,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mods(ctrl: bool, opt: bool, shift: bool, cmd: bool) -> ModifierState {
        ModifierState {
            control_held: ctrl,
            option_held: opt,
            shift_held: shift,
            command_held: cmd,
        }
    }

    #[test]
    fn trigger_hotkeys_match_expected_modifiers() {
        assert!(TriggerHotkey::ControlOption.is_triggered(mods(true, true, false, false)));
        assert!(!TriggerHotkey::ControlOption.is_triggered(mods(false, true, false, false)));
        assert!(!TriggerHotkey::ControlOption.is_triggered(mods(true, false, false, false)));

        assert!(TriggerHotkey::OptionOnly.is_triggered(mods(false, true, false, false)));
        assert!(!TriggerHotkey::OptionOnly.is_triggered(mods(true, false, false, false)));

        assert!(TriggerHotkey::ControlShift.is_triggered(mods(true, false, true, false)));
        assert!(!TriggerHotkey::ControlShift.is_triggered(mods(true, false, false, false)));

        assert!(TriggerHotkey::CommandOption.is_triggered(mods(false, true, false, true)));
        assert!(!TriggerHotkey::CommandOption.is_triggered(mods(false, true, false, false)));

        assert!(!TriggerHotkey::ToggleOnly.is_triggered(mods(true, true, true, true)));
    }

    #[test]
    fn control_shift_avoids_erase_collision_by_using_option() {
        // Holding Control+Shift activates ControlShift without triggering erase mode
        let trigger_only = mods(true, false, true, false);
        assert!(TriggerHotkey::ControlShift.is_triggered(trigger_only));
        assert!(!TriggerHotkey::ControlShift.is_erase_held(trigger_only));

        // Adding Option while holding Control+Shift activates erase mode
        let with_option = mods(true, true, true, false);
        assert!(TriggerHotkey::ControlShift.is_erase_held(with_option));

        // Default ControlOption uses Shift for erase mode
        assert!(!TriggerHotkey::ControlOption.is_erase_held(mods(true, true, false, false)));
        assert!(TriggerHotkey::ControlOption.is_erase_held(mods(true, true, true, false)));
    }

    #[test]
    fn app_language_defaults_to_english_and_round_trips_json() {
        assert_eq!(AppLanguage::default(), AppLanguage::En);
        assert_eq!(AppSettings::default().language, AppLanguage::En);
        assert_eq!(serde_json::to_string(&AppLanguage::En).unwrap(), "\"en\"");
        assert_eq!(serde_json::to_string(&AppLanguage::Ko).unwrap(), "\"ko\"");
        assert_eq!(
            serde_json::from_str::<AppLanguage>("\"en\"").unwrap(),
            AppLanguage::En
        );
        assert_eq!(
            serde_json::from_str::<AppLanguage>("\"ko\"").unwrap(),
            AppLanguage::Ko
        );
    }
}
