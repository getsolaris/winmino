export type DominoKind = "classic" | "heavy_steel" | "light_neon";
export type GadgetKind =
  | "marble"
  | "ramp"
  | "trampoline"
  | "seesaw"
  | "spinner"
  | "portal"
  | "goal_bell";
export type PlaceableKind = DominoKind | GadgetKind;
export type GravityPreset = "earth" | "moon" | "slow_mo";
export type WindowMotionMode = "attach" | "inertia";
export type SoundMode = "realistic" | "musical";
export type AppLanguage = "en" | "ko";
export type SystemTheme = "light" | "dark";
export type TriggerHotkey =
  | "control_option"
  | "option_only"
  | "control_shift"
  | "command_option"
  | "toggle_only";

export interface TriggerHotkeyMeta {
  value: TriggerHotkey;
  optionLabel: string;
  shortKey: string;
  eraseKey: string;
  footerHint: string;
}

export const TRIGGER_HOTKEY_META: Record<TriggerHotkey, TriggerHotkeyMeta> = {
  control_option: {
    value: "control_option",
    optionLabel: "⌃⌥ Control + Option",
    shortKey: "⌃⌥",
    eraseKey: "⇧ Shift",
    footerHint: "⌃⌥ Click/Drag · ⇧ Erase · ⌘⇧D Toggle",
  },
  option_only: {
    value: "option_only",
    optionLabel: "⌥ Option",
    shortKey: "⌥",
    eraseKey: "⇧ Shift",
    footerHint: "⌥ Click/Drag · ⇧ Erase · ⌘⇧D Toggle",
  },
  control_shift: {
    value: "control_shift",
    optionLabel: "⌃⇧ Control + Shift",
    shortKey: "⌃⇧",
    eraseKey: "⌥ Option",
    footerHint: "⌃⇧ Click/Drag · ⌥ Erase · ⌘⇧D Toggle",
  },
  command_option: {
    value: "command_option",
    optionLabel: "⌘⌥ Command + Option",
    shortKey: "⌘⌥",
    eraseKey: "⇧ Shift",
    footerHint: "⌘⌥ Click/Drag · ⇧ Erase · ⌘⇧D Toggle",
  },
  toggle_only: {
    value: "toggle_only",
    optionLabel: "⌘⇧D Toggle Only",
    shortKey: "⌘⇧D",
    eraseKey: "⇧ Shift",
    footerHint: "⌘⇧D Toggle · ⇧ Erase · Right-click Push",
  },
};

export interface AppSettings {
  selected_kind: PlaceableKind;
  gravity: GravityPreset;
  window_motion: WindowMotionMode;
  sound_enabled: boolean;
  sound_volume: number;
  sound_mode?: SoundMode;
  placement_mode: boolean;
  show_window_guides: boolean;
  auto_slow_mo?: boolean;
  webhook_enabled?: boolean;
  webhook_port?: number;
  trigger_hotkey: TriggerHotkey;
  language?: AppLanguage;
}

export interface Ledge {
  window_id: number;
  x1: number;
  x2: number;
  y: number;
  vx: number;
  vy: number;
  is_screen_floor: boolean;
}

export interface DominoRenderState {
  id: number;
  kind: PlaceableKind;
  x: number;
  y: number;
  angle: number;
  width: number;
  height: number;
  direction?: number;
  sleeping: boolean;
  bounce?: number;
  pair_id?: number | null;
}

export interface RunStats {
  fallen_count: number;
  total_dominoes: number;
  chain_elapsed_secs: number;
  goal_reached: boolean;
  goal_reached_seq: number;
  slowmo_active: boolean;
}

export interface ClackEvent {
  x: number;
  y: number;
  intensity: number;
  kind: PlaceableKind;
}

export interface FramePayload {
  dominoes: DominoRenderState[];
  ledges: Ledge[];
  clacks: ClackEvent[];
  interactive: boolean;
  erase_mode: boolean;
  active_simulation: boolean;
  selected_kind: PlaceableKind;
  can_replay: boolean;
  domino_count: number;
  show_window_guides: boolean;
  sound_enabled: boolean;
  sound_volume: number;
  sound_mode?: SoundMode;
  trigger_hotkey: TriggerHotkey;
  gravity?: GravityPreset;
  placement_direction?: number;
  language?: AppLanguage;
  run_stats?: RunStats;
  display_origin_x?: number;
  display_origin_y?: number;
}

export interface UiStatus {
  settings: AppSettings;
  domino_count: number;
  active_simulation: boolean;
  can_replay: boolean;
  window_count: number;
  placement_direction?: number;
  webhook_active?: boolean;
  run_stats?: RunStats;
}

export interface PlaceableVisualSpec {
  label: string;
  category: "domino" | "gadget";
  width: number;
  height: number;
  autoSpacing: number;
  supportsDirection: boolean;
  fillTop: string;
  fillBottom: string;
  stroke: string;
  pipColor: string;
  particleColor: string;
  glow?: string;
}

export const PLACEABLE_SPECS: Record<PlaceableKind, PlaceableVisualSpec> = {
  classic: {
    label: "Classic Domino",
    category: "domino",
    width: 11,
    height: 46,
    autoSpacing: 24,
    supportsDirection: false,
    fillTop: "#fbf6ea",
    fillBottom: "#e7d8be",
    stroke: "#8f7a5b",
    pipColor: "#2d3242",
    particleColor: "#f3e3c2",
  },
  heavy_steel: {
    label: "Heavy Steel",
    category: "domino",
    width: 14,
    height: 54,
    autoSpacing: 28,
    supportsDirection: false,
    fillTop: "#64748b",
    fillBottom: "#334155",
    stroke: "#0f172a",
    pipColor: "#f59e0b",
    particleColor: "#fbbf24",
  },
  light_neon: {
    label: "Light Neon",
    category: "domino",
    width: 9,
    height: 40,
    autoSpacing: 21,
    supportsDirection: false,
    fillTop: "#38bdf8",
    fillBottom: "#818cf8",
    stroke: "#e0f2fe",
    pipColor: "#ffffff",
    particleColor: "#67e8f9",
    glow: "rgba(56, 189, 248, 0.55)",
  },
  marble: {
    label: "Marble",
    category: "gadget",
    width: 24,
    height: 24,
    autoSpacing: 34,
    supportsDirection: true,
    fillTop: "#e0f2fe",
    fillBottom: "#0284c7",
    stroke: "#0369a1",
    pipColor: "#ffffff",
    particleColor: "#7dd3fc",
  },
  ramp: {
    label: "Ramp",
    category: "gadget",
    width: 126,
    height: 10,
    autoSpacing: 132,
    supportsDirection: true,
    fillTop: "#d6b88d",
    fillBottom: "#b0895a",
    stroke: "#6e5130",
    pipColor: "#5c4024",
    particleColor: "#e2c799",
  },
  trampoline: {
    label: "Trampoline",
    category: "gadget",
    width: 72,
    height: 14,
    autoSpacing: 84,
    supportsDirection: true,
    fillTop: "#38bdf8",
    fillBottom: "#0284c7",
    stroke: "#0f172a",
    pipColor: "#e0f2fe",
    particleColor: "#38bdf8",
  },
  seesaw: {
    label: "Seesaw",
    category: "gadget",
    width: 128,
    height: 8,
    autoSpacing: 140,
    supportsDirection: false,
    fillTop: "#d4a373",
    fillBottom: "#a97142",
    stroke: "#5c3d24",
    pipColor: "#3f2a18",
    particleColor: "#ddb892",
  },
  spinner: {
    label: "Spinner",
    category: "gadget",
    width: 68,
    height: 68,
    autoSpacing: 76,
    supportsDirection: false,
    fillTop: "#e2e8f0",
    fillBottom: "#94a3b8",
    stroke: "#334155",
    pipColor: "#0f172a",
    particleColor: "#cbd5e1",
  },
  portal: {
    label: "Portal",
    category: "gadget",
    width: 36,
    height: 44,
    autoSpacing: 52,
    supportsDirection: true,
    fillTop: "#38bdf8",
    fillBottom: "#6366f1",
    stroke: "#312e81",
    pipColor: "#ffffff",
    particleColor: "#818cf8",
  },
  goal_bell: {
    label: "Goal Bell",
    category: "gadget",
    width: 34,
    height: 44,
    autoSpacing: 48,
    supportsDirection: false,
    fillTop: "#fbbf24",
    fillBottom: "#d97706",
    stroke: "#78350f",
    pipColor: "#fef3c7",
    particleColor: "#f59e0b",
  },
};

export const DOMINO_SPECS = PLACEABLE_SPECS;

export function isGadgetKind(kind: PlaceableKind): kind is GadgetKind {
  return PLACEABLE_SPECS[kind].category === "gadget";
}
