export type DominoKind = "classic" | "heavy_steel" | "light_neon";
export type GadgetKind = "marble" | "ramp" | "trampoline" | "seesaw";
export type PlaceableKind = DominoKind | GadgetKind;
export type GravityPreset = "earth" | "moon" | "slow_mo";
export type WindowMotionMode = "attach" | "inertia";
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
  placement_mode: boolean;
  show_window_guides: boolean;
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
  trigger_hotkey: TriggerHotkey;
  gravity?: GravityPreset;
  placement_direction?: number;
  language?: AppLanguage;
}

export interface UiStatus {
  settings: AppSettings;
  domino_count: number;
  active_simulation: boolean;
  can_replay: boolean;
  window_count: number;
  placement_direction?: number;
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
};

export const DOMINO_SPECS = PLACEABLE_SPECS;

export function isGadgetKind(kind: PlaceableKind): kind is GadgetKind {
  return PLACEABLE_SPECS[kind].category === "gadget";
}
