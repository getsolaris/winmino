import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { DominoAudio } from "./audio";
import { getMessages, interpolate, normalizeLanguage } from "./i18n";
import { initSystemThemeSync } from "./theme";
import {
  isGadgetKind,
  PLACEABLE_SPECS,
  TRIGGER_HOTKEY_META,
  type DominoRenderState,
  type FramePayload,
  type GravityPreset,
  type Ledge,
  type PlaceableKind,
} from "./types";

const PIXELS_PER_METER = 60;
const RAMP_TILT_RAD = 0.28;
const SEESAW_FULCRUM_HEIGHT_PX = 24;
const MARBLE_RADIUS_PX = 12;
const RAMP_BOTTOM_OFFSET_PX =
  (PLACEABLE_SPECS.ramp.width * 0.5) * Math.sin(RAMP_TILT_RAD) +
  (PLACEABLE_SPECS.ramp.height * 0.5) * Math.cos(RAMP_TILT_RAD);
const TRAMPOLINE_LAUNCH_VX_PX = 4.2 * PIXELS_PER_METER;
const TRAMPOLINE_LAUNCH_VY_PX = -6.8 * PIXELS_PER_METER;
const PORTAL_EXIT_SPEED_PX = 3.8 * PIXELS_PER_METER;
const PORTAL_PAIR_COLORS: Array<[string, string]> = [
  ["#38bdf8", "#007aff"],
  ["#c084fc", "#af52de"],
  ["#4ade80", "#34c759"],
  ["#fbbf24", "#ff9500"],
];
const CONFETTI_COLORS = ["#007aff", "#34c759", "#ff9500", "#ff3b30", "#af52de", "#ffcc00"];

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  size: number;
  color: string;
}

interface PreviewPlacement {
  x: number;
  y: number;
  angle: number;
  direction: number;
  ledge?: Ledge;
}

const canvas = document.getElementById("stage") as HTMLCanvasElement;
const ctx = canvas.getContext("2d")!;
const hudEl = document.getElementById("hud") as HTMLDivElement;
const hudLabelEl = document.getElementById("hud-label") as HTMLSpanElement;
const hudHintEl = document.getElementById("hud-hint") as HTMLSpanElement;
const goalToastEl = document.getElementById("goal-toast") as HTMLDivElement;
const goalToastTitleEl = document.getElementById("goal-toast-title") as HTMLSpanElement;
const goalToastMetaEl = document.getElementById("goal-toast-meta") as HTMLSpanElement;

const audio = new DominoAudio();
const particles: Particle[] = [];

initSystemThemeSync();

let latestFrame: FramePayload | null = null;
let pointer = { x: -999, y: -999, inside: false };
let draggingPlace = false;
let draggingErase = false;
let lastPlacedPos: { x: number; y: number } | null = null;
let rightDragStart: { x: number; y: number } | null = null;
let lastWheelFlipAt = 0;
let lastEraseAt = 0;
let canvasDirty = true;
let lastGoalSeq = 0;
let goalToastHideTimer: number | null = null;

function resetInteractionState(): void {
  draggingPlace = false;
  draggingErase = false;
  lastPlacedPos = null;
  rightDragStart = null;
  pointer.inside = false;
}

function displayOrigin(): { x: number; y: number } {
  return {
    x: latestFrame?.display_origin_x ?? 0,
    y: latestFrame?.display_origin_y ?? 0,
  };
}

function toWorldPoint(clientX: number, clientY: number): { x: number; y: number } {
  const origin = displayOrigin();
  return { x: clientX + origin.x, y: clientY + origin.y };
}

function resizeCanvas(): void {
  const dpr = window.devicePixelRatio || 1;
  const w = window.innerWidth;
  const h = window.innerHeight;
  canvas.width = Math.floor(w * dpr);
  canvas.height = Math.floor(h * dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
}

resizeCanvas();
window.addEventListener("resize", resizeCanvas);

function gravityPxPerSec2(preset: GravityPreset | undefined): number {
  const gMps2 = preset === "moon" ? 2.2 : 9.81;
  return gMps2 * PIXELS_PER_METER;
}

function findSnapLedge(
  x: number,
  y: number,
  halfW: number,
  horizMargin: number,
  ledges: Ledge[]
): { x: number; ledge: Ledge } | null {
  let best: { score: number; x: number; ledge: Ledge } | null = null;

  for (const ledge of ledges) {
    if (x < ledge.x1 - horizMargin || x > ledge.x2 + horizMargin) continue;
    const dy = Math.abs(y - ledge.y);
    if (dy > 85) continue;

    const minX = ledge.x1 + halfW;
    const maxX = ledge.x2 - halfW;
    if (maxX < minX) continue;

    const snappedX = Math.max(minX, Math.min(maxX, x));
    const score = dy + Math.abs(snappedX - x) * 0.5;
    if (!best || score < best.score) {
      best = { score, x: snappedX, ledge };
    }
  }

  return best ? { x: best.x, ledge: best.ledge } : null;
}

function findSnapGadgetSurface(
  x: number,
  y: number,
  itemHalfH: number,
  allowRamp: boolean,
  items: DominoRenderState[]
): { x: number; y: number } | null {
  let best: { dy: number; x: number; y: number } | null = null;

  for (const item of items) {
    if (item.kind !== "seesaw" && !(allowRamp && item.kind === "ramp")) continue;
    const usableHalfW = item.width * 0.5 - 8;
    const dx = x - item.x;
    if (Math.abs(dx) > usableHalfW) continue;

    const surfaceY =
      item.y + dx * Math.tan(item.angle) - (item.height * 0.5) / Math.max(0.5, Math.cos(item.angle));
    const dy = Math.abs(y - surfaceY);
    if (dy > 42) continue;

    if (!best || dy < best.dy) {
      best = { dy, x, y: surfaceY - itemHalfH - 1.5 };
    }
  }

  return best ? { x: best.x, y: best.y } : null;
}

function computePreviewPlacement(
  x: number,
  y: number,
  frame: FramePayload
): PreviewPlacement | null {
  const kind = frame.selected_kind;
  const spec = PLACEABLE_SPECS[kind];
  const dir = (frame.placement_direction ?? 1) < 0 ? -1 : 1;

  if (kind === "ramp") {
    const angle = dir * RAMP_TILT_RAD;
    let bestLedge: { dy: number; ledge: Ledge } | null = null;
    for (const ledge of frame.ledges) {
      if (x < ledge.x1 + 10 || x > ledge.x2 - 10) continue;
      const dy = Math.abs(y - ledge.y);
      if (dy <= 38 && (!bestLedge || dy < bestLedge.dy)) {
        bestLedge = { dy, ledge };
      }
    }
    if (bestLedge) {
      return {
        x,
        y: bestLedge.ledge.y - RAMP_BOTTOM_OFFSET_PX,
        angle,
        direction: dir,
        ledge: bestLedge.ledge,
      };
    }
    return { x, y, angle, direction: dir };
  }

  if (kind === "trampoline") {
    const snap = findSnapLedge(x, y, 22, 28, frame.ledges);
    if (!snap) return null;
    return {
      x: snap.x,
      y: snap.ledge.y - spec.height * 0.5 - 0.5,
      angle: 0,
      direction: dir,
      ledge: snap.ledge,
    };
  }

  if (kind === "seesaw") {
    const snap = findSnapLedge(x, y, 36, 32, frame.ledges);
    if (!snap) return null;
    return {
      x: snap.x,
      y: snap.ledge.y - SEESAW_FULCRUM_HEIGHT_PX,
      angle: 0,
      direction: dir,
      ledge: snap.ledge,
    };
  }

  if (kind === "spinner") {
    let bestLedge: { dy: number; ledge: Ledge } | null = null;
    for (const ledge of frame.ledges) {
      if (x < ledge.x1 + 12 || x > ledge.x2 - 12) continue;
      const dy = Math.abs(y - (ledge.y - spec.height * 0.5 - 6));
      if (dy <= 28 && (!bestLedge || dy < bestLedge.dy)) {
        bestLedge = { dy, ledge };
      }
    }
    if (bestLedge) {
      return {
        x,
        y: bestLedge.ledge.y - spec.height * 0.5 - 6,
        angle: 0,
        direction: dir,
        ledge: bestLedge.ledge,
      };
    }
    return { x, y, angle: 0, direction: dir };
  }

  if (kind === "portal") {
    let bestLedge: { dy: number; ledge: Ledge } | null = null;
    for (const ledge of frame.ledges) {
      if (x < ledge.x1 + 12 || x > ledge.x2 - 12) continue;
      const dy = Math.abs(y - ledge.y);
      if (dy <= 34 && (!bestLedge || dy < bestLedge.dy)) {
        bestLedge = { dy, ledge };
      }
    }
    if (bestLedge) {
      return {
        x,
        y: bestLedge.ledge.y - spec.height * 0.5 - 4,
        angle: 0,
        direction: dir,
        ledge: bestLedge.ledge,
      };
    }
    return { x, y, angle: 0, direction: dir };
  }

  if (kind === "goal_bell") {
    const snap = findSnapLedge(x, y, 17, 26, frame.ledges);
    if (!snap) return null;
    return {
      x: snap.x,
      y: snap.ledge.y - spec.height * 0.5 - 0.5,
      angle: 0,
      direction: dir,
      ledge: snap.ledge,
    };
  }

  if (kind === "marble") {
    const surface = findSnapGadgetSurface(x, y, MARBLE_RADIUS_PX, true, frame.dominoes);
    if (surface) {
      return { x: surface.x, y: surface.y, angle: 0, direction: dir };
    }
    const snap = findSnapLedge(x, y, MARBLE_RADIUS_PX, 16, frame.ledges);
    if (!snap) return null;
    return {
      x: snap.x,
      y: snap.ledge.y - MARBLE_RADIUS_PX - 0.5,
      angle: 0,
      direction: dir,
      ledge: snap.ledge,
    };
  }

  const surface = findSnapGadgetSurface(x, y, spec.height * 0.5, false, frame.dominoes);
  if (surface) {
    return { x: surface.x, y: surface.y, angle: 0, direction: dir };
  }
  const snap = findSnapLedge(x, y, spec.width * 0.5, 16, frame.ledges);
  if (!snap) return null;
  return {
    x: snap.x,
    y: snap.ledge.y - spec.height * 0.5 - 0.5,
    angle: 0,
    direction: dir,
    ledge: snap.ledge,
  };
}

function isEraseAction(e: PointerEvent, frame: FramePayload): boolean {
  if (frame.trigger_hotkey === "control_shift") {
    return e.altKey;
  }
  return e.shiftKey || frame.erase_mode;
}

function spawnGoalConfetti(x: number, y: number): void {
  const count = 28;
  for (let i = 0; i < count; i++) {
    const angle = -Math.PI * 0.1 - Math.random() * Math.PI * 0.8;
    const speed = 90 + Math.random() * 190;
    particles.push({
      x,
      y: y - 10,
      vx: Math.cos(angle) * speed,
      vy: Math.sin(angle) * speed - 40,
      life: 0,
      maxLife: 0.75 + Math.random() * 0.45,
      size: 2.6 + Math.random() * 2.4,
      color: CONFETTI_COLORS[i % CONFETTI_COLORS.length],
    });
  }
}

function showGoalToast(frame: FramePayload): void {
  const stats = frame.run_stats;
  if (!stats) return;
  const lang = normalizeLanguage(frame.language);
  const messages = getMessages(lang);
  goalToastTitleEl.textContent = messages.hud.goalReached;
  goalToastMetaEl.textContent = interpolate(messages.hud.goalMeta, {
    fallen: stats.fallen_count,
    seconds: stats.chain_elapsed_secs.toFixed(1),
  });
  goalToastEl.classList.add("visible");
  if (goalToastHideTimer !== null) {
    window.clearTimeout(goalToastHideTimer);
  }
  goalToastHideTimer = window.setTimeout(() => {
    goalToastEl.classList.remove("visible");
    goalToastHideTimer = null;
  }, 4200);
}

function hideGoalToast(): void {
  if (goalToastHideTimer !== null) {
    window.clearTimeout(goalToastHideTimer);
    goalToastHideTimer = null;
  }
  goalToastEl.classList.remove("visible");
}

function spawnImpactParticles(
  x: number,
  y: number,
  intensity: number,
  kind: PlaceableKind
): void {
  if (particles.length >= 160) return;
  const count = Math.min(8, Math.max(3, Math.round(intensity * 7)));
  const color = PLACEABLE_SPECS[kind].particleColor;
  for (let i = 0; i < count; i++) {
    const angle = -Math.PI * Math.random();
    const speed = 35 + Math.random() * 95 * intensity;
    particles.push({
      x,
      y,
      vx: Math.cos(angle) * speed,
      vy: Math.sin(angle) * speed - 20,
      life: 0,
      maxLife: 0.24 + Math.random() * 0.22,
      size: 1.8 + Math.random() * 2.2,
      color,
    });
  }
}

async function tryPlace(x: number, y: number): Promise<boolean> {
  try {
    const placed = await invoke<boolean>("place_domino", { x, y });
    if (placed && latestFrame?.sound_enabled) {
      audio.playPlace(latestFrame.selected_kind, latestFrame.sound_volume);
    }
    return placed;
  } catch {
    return false;
  }
}

canvas.addEventListener("contextmenu", (e) => e.preventDefault());

// Direction flip via `R` is handled in the Rust simulation loop via OS key-state polling
// so it works reliably even when the click-through overlay webview is unfocused.

window.addEventListener(
  "wheel",
  (e) => {
    if (!latestFrame?.interactive) return;
    if (!PLACEABLE_SPECS[latestFrame.selected_kind].supportsDirection) return;
    const now = performance.now();
    if (now - lastWheelFlipAt < 320) return;
    if (Math.abs(e.deltaY) >= 12 || Math.abs(e.deltaX) >= 12) {
      lastWheelFlipAt = now;
      invoke("flip_placement_direction").catch(() => {});
    }
  },
  { passive: true }
);

canvas.addEventListener("pointerleave", () => {
  pointer.inside = false;
});

window.addEventListener("blur", resetInteractionState);
window.addEventListener("pointercancel", resetInteractionState);

canvas.addEventListener("pointermove", (e) => {
  const world = toWorldPoint(e.clientX, e.clientY);
  pointer = { x: world.x, y: world.y, inside: true };
  if (!latestFrame?.interactive) return;

  if ((e.buttons & 1) === 0) {
    draggingPlace = false;
    draggingErase = false;
    lastPlacedPos = null;
    return;
  }

  const erasingNow = isEraseAction(e, latestFrame);
  if (draggingErase || erasingNow) {
    const now = performance.now();
    if (now - lastEraseAt >= 24) {
      lastEraseAt = now;
      invoke("erase_at", { x: world.x, y: world.y }).catch(() => {});
    }
    return;
  }

  if (draggingPlace && lastPlacedPos && !isGadgetKind(latestFrame.selected_kind)) {
    const spec = PLACEABLE_SPECS[latestFrame.selected_kind];
    const preview = computePreviewPlacement(world.x, world.y, latestFrame);
    if (!preview) return;

    const dx = preview.x - lastPlacedPos.x;
    const dy = preview.y - lastPlacedPos.y;
    const dist = Math.hypot(dx, dy);
    if (dist >= spec.autoSpacing) {
      lastPlacedPos = { x: preview.x, y: preview.y };
      void tryPlace(world.x, world.y);
    }
  }
});

canvas.addEventListener("pointerdown", (e) => {
  if (!latestFrame?.interactive) return;
  const world = toWorldPoint(e.clientX, e.clientY);
  pointer = { x: world.x, y: world.y, inside: true };

  if (e.button === 2) {
    rightDragStart = { x: world.x, y: world.y };
    return;
  }

  if (e.button !== 0) return;

  if (isEraseAction(e, latestFrame)) {
    draggingErase = true;
    lastEraseAt = performance.now();
    invoke("erase_at", { x: world.x, y: world.y }).catch(() => {});
    return;
  }

  const preview = computePreviewPlacement(world.x, world.y, latestFrame);
  if (preview) {
    draggingPlace = !isGadgetKind(latestFrame.selected_kind);
    lastPlacedPos = { x: preview.x, y: preview.y };
    void tryPlace(world.x, world.y);
  } else {
    draggingPlace = false;
    lastPlacedPos = null;
  }
});

window.addEventListener("pointerup", (e) => {
  if (e.button === 2) {
    if (rightDragStart) {
      const world = toWorldPoint(e.clientX, e.clientY);
      const dx = world.x - rightDragStart.x;
      const dirX = Math.abs(dx) > 6 ? Math.sign(dx) : 1;
      invoke("push_at", { x: rightDragStart.x, y: rightDragStart.y, dirX }).catch(() => {});
      rightDragStart = null;
    }
    return;
  }
  if (e.button === 0) {
    draggingPlace = false;
    draggingErase = false;
    lastPlacedPos = null;
  }
});

function drawRoundedRect(
  c: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number
): void {
  c.beginPath();
  c.moveTo(x + r, y);
  c.lineTo(x + w - r, y);
  c.quadraticCurveTo(x + w, y, x + w, y + r);
  c.lineTo(x + w, y + h - r);
  c.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  c.lineTo(x + r, y + h);
  c.quadraticCurveTo(x, y + h, x, y + h - r);
  c.lineTo(x, y + r);
  c.quadraticCurveTo(x, y, x + r, y);
  c.closePath();
}

function drawDominoTile(d: DominoRenderState, alpha = 1): void {
  const spec = PLACEABLE_SPECS[d.kind];
  const hw = d.width * 0.5;
  const hh = d.height * 0.5;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);
  ctx.rotate(d.angle);

  if (spec.glow) {
    ctx.shadowColor = spec.glow;
    ctx.shadowBlur = 12;
  } else {
    ctx.shadowColor = "rgba(0, 0, 0, 0.26)";
    ctx.shadowBlur = 5;
    ctx.shadowOffsetY = 2;
  }

  const grad = ctx.createLinearGradient(-hw, -hh, hw, hh);
  grad.addColorStop(0, spec.fillTop);
  grad.addColorStop(1, spec.fillBottom);

  drawRoundedRect(ctx, -hw, -hh, d.width, d.height, 2.5);
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = spec.stroke;
  ctx.stroke();

  ctx.fillStyle = spec.pipColor;
  ctx.globalAlpha = alpha * 0.72;
  ctx.fillRect(-hw + 2, -0.75, d.width - 4, 1.5);

  ctx.globalAlpha = alpha * 0.88;
  const pipR = Math.max(1.3, d.width * 0.14);
  ctx.beginPath();
  ctx.arc(0, -hh * 0.48, pipR, 0, Math.PI * 2);
  ctx.arc(0, hh * 0.48, pipR, 0, Math.PI * 2);
  ctx.fill();

  if (d.kind === "heavy_steel") {
    ctx.fillStyle = "#f59e0b";
    ctx.fillRect(-hw + 1.5, -hh + 3, d.width - 3, 2.5);
  }

  ctx.restore();
}

function drawMarble(d: DominoRenderState, alpha = 1): void {
  const r = d.width * 0.5;
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);

  ctx.shadowColor = "rgba(0, 0, 0, 0.28)";
  ctx.shadowBlur = 6;
  ctx.shadowOffsetY = 2;

  const grad = ctx.createRadialGradient(-r * 0.35, -r * 0.35, r * 0.12, 0, 0, r);
  grad.addColorStop(0, "#f0f9ff");
  grad.addColorStop(0.35, "#38bdf8");
  grad.addColorStop(0.85, "#0284c7");
  grad.addColorStop(1, "#0c4a6e");

  ctx.beginPath();
  ctx.arc(0, 0, r, 0, Math.PI * 2);
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = "rgba(12, 74, 110, 0.85)";
  ctx.stroke();

  ctx.save();
  ctx.rotate(d.angle);
  ctx.strokeStyle = "rgba(255, 255, 255, 0.38)";
  ctx.lineWidth = 1.6;
  ctx.beginPath();
  ctx.arc(0, 0, r * 0.56, -0.5, 1.3);
  ctx.stroke();
  ctx.fillStyle = "rgba(255, 255, 255, 0.65)";
  ctx.beginPath();
  ctx.arc(r * 0.48, 0, 1.8, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();

  ctx.fillStyle = "rgba(255, 255, 255, 0.78)";
  ctx.beginPath();
  ctx.ellipse(-r * 0.32, -r * 0.34, r * 0.28, r * 0.16, -0.6, 0, Math.PI * 2);
  ctx.fill();

  ctx.restore();
}

function drawRamp(d: DominoRenderState, alpha = 1): void {
  const hw = d.width * 0.5;
  const hh = d.height * 0.5;
  const dir = (d.direction ?? 1) < 0 ? -1 : 1;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);
  ctx.rotate(d.angle);

  ctx.shadowColor = "rgba(0, 0, 0, 0.25)";
  ctx.shadowBlur = 6;
  ctx.shadowOffsetY = 2;

  const grad = ctx.createLinearGradient(0, -hh, 0, hh);
  grad.addColorStop(0, "#e5cca3");
  grad.addColorStop(0.55, "#c59d6c");
  grad.addColorStop(1, "#9a7446");

  drawRoundedRect(ctx, -hw, -hh, d.width, d.height, 3);
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = "#6e5130";
  ctx.stroke();

  ctx.fillStyle = "rgba(255, 255, 255, 0.45)";
  ctx.fillRect(-hw + 3, -hh + 1, d.width - 6, 1.5);

  ctx.strokeStyle = "rgba(92, 64, 36, 0.6)";
  ctx.lineWidth = 1.3;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  for (const offset of [-32, 0, 32]) {
    ctx.beginPath();
    ctx.moveTo(offset - dir * 3, -2.2);
    ctx.lineTo(offset + dir * 2.5, 0.3);
    ctx.lineTo(offset - dir * 3, 2.8);
    ctx.stroke();
  }

  ctx.restore();
}

function drawTrampoline(d: DominoRenderState, alpha = 1, showDirectionArrow = false): void {
  const hw = d.width * 0.5;
  const hh = d.height * 0.5;
  const dir = (d.direction ?? 1) < 0 ? -1 : 1;
  const bounce = Math.max(0, Math.min(1, d.bounce ?? 0));
  const compressY = Math.sin(bounce * Math.PI) * 4.5;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);
  ctx.rotate(d.angle);

  const springTopY = -hh + 5 + compressY;
  const springBotY = hh + 0.5;
  ctx.strokeStyle = "#64748b";
  ctx.lineWidth = 1.6;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  for (const sx of [-hw + 12, hw - 12]) {
    const midY = (springTopY + springBotY) * 0.5;
    ctx.beginPath();
    ctx.moveTo(sx, springTopY);
    ctx.lineTo(sx - 4, springTopY + (midY - springTopY) * 0.5);
    ctx.lineTo(sx + 4, midY);
    ctx.lineTo(sx - 4, midY + (springBotY - midY) * 0.5);
    ctx.lineTo(sx, springBotY);
    ctx.stroke();

    ctx.fillStyle = "#334155";
    ctx.fillRect(sx - 6, springBotY - 1, 12, 2.2);
  }

  ctx.shadowColor =
    bounce > 0.05 ? "rgba(10, 132, 255, 0.45)" : "rgba(0, 0, 0, 0.24)";
  ctx.shadowBlur = bounce > 0.05 ? 10 : 4;
  ctx.shadowOffsetY = 1.5;

  const padH = 7;
  const padY = -hh + compressY;
  const grad = ctx.createLinearGradient(0, padY, 0, padY + padH);
  grad.addColorStop(0, bounce > 0.1 ? "#7dd3fc" : "#38bdf8");
  grad.addColorStop(1, "#007aff");

  drawRoundedRect(ctx, -hw, padY, d.width, padH, 3.5);
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = "#0f172a";
  ctx.stroke();

  ctx.strokeStyle = "rgba(255, 255, 255, 0.85)";
  ctx.lineWidth = 1.4;
  ctx.beginPath();
  ctx.moveTo(-dir * 4, padY + 2);
  ctx.lineTo(dir * 3, padY + padH * 0.5);
  ctx.lineTo(-dir * 4, padY + padH - 2);
  ctx.stroke();

  if (showDirectionArrow) {
    ctx.strokeStyle = "rgba(0, 122, 255, 0.78)";
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(0, padY - 4);
    ctx.lineTo(dir * 12, padY - 16);
    ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(dir * 7, padY - 16);
    ctx.lineTo(dir * 12, padY - 16);
    ctx.lineTo(dir * 12, padY - 11);
    ctx.stroke();
  }

  ctx.restore();
}

function drawSeesaw(d: DominoRenderState, alpha = 1): void {
  const hw = d.width * 0.5;
  const hh = d.height * 0.5;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);

  ctx.fillStyle = "#52525b";
  ctx.strokeStyle = "#27272a";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(0, 1);
  ctx.lineTo(14, SEESAW_FULCRUM_HEIGHT_PX);
  ctx.lineTo(-14, SEESAW_FULCRUM_HEIGHT_PX);
  ctx.closePath();
  ctx.fill();
  ctx.stroke();

  ctx.save();
  ctx.rotate(d.angle);

  ctx.shadowColor = "rgba(0, 0, 0, 0.26)";
  ctx.shadowBlur = 5;
  ctx.shadowOffsetY = 2;

  const grad = ctx.createLinearGradient(0, -hh, 0, hh);
  grad.addColorStop(0, "#ddb892");
  grad.addColorStop(1, "#a97142");

  drawRoundedRect(ctx, -hw, -hh, d.width, d.height, 2.5);
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = "#5c3d24";
  ctx.stroke();

  ctx.fillStyle = "#8b5a2b";
  for (const side of [-1, 1]) {
    const lipX = side < 0 ? -hw : hw - 5;
    drawRoundedRect(ctx, lipX, -hh - 6.5, 5, 7, 1.5);
    ctx.fill();
    ctx.stroke();
  }

  ctx.restore();

  ctx.fillStyle = "#e4e4e7";
  ctx.strokeStyle = "#27272a";
  ctx.lineWidth = 1.2;
  ctx.beginPath();
  ctx.arc(0, 0, 3.6, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();

  ctx.restore();
}

function drawSpinner(d: DominoRenderState, alpha = 1): void {
  const halfSpan = d.width * 0.5;
  const bladeHalfH = 4;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);
  ctx.rotate(d.angle);

  ctx.shadowColor = "rgba(0, 0, 0, 0.24)";
  ctx.shadowBlur = 5;
  ctx.shadowOffsetY = 2;

  const gradH = ctx.createLinearGradient(0, -bladeHalfH, 0, bladeHalfH);
  gradH.addColorStop(0, "#f1f5f9");
  gradH.addColorStop(1, "#94a3b8");

  drawRoundedRect(ctx, -halfSpan, -bladeHalfH, d.width, bladeHalfH * 2, 3);
  ctx.fillStyle = gradH;
  ctx.fill();
  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = "#475569";
  ctx.stroke();

  const gradV = ctx.createLinearGradient(-bladeHalfH, 0, bladeHalfH, 0);
  gradV.addColorStop(0, "#f1f5f9");
  gradV.addColorStop(1, "#94a3b8");
  drawRoundedRect(ctx, -bladeHalfH, -halfSpan, bladeHalfH * 2, d.width, 3);
  ctx.fillStyle = gradV;
  ctx.fill();
  ctx.stroke();

  // Accent tips on each blade so rotation reads clearly
  ctx.fillStyle = "#007aff";
  ctx.fillRect(-halfSpan + 2, -bladeHalfH + 1.5, 6, bladeHalfH * 2 - 3);
  ctx.fillRect(halfSpan - 8, -bladeHalfH + 1.5, 6, bladeHalfH * 2 - 3);
  ctx.fillRect(-bladeHalfH + 1.5, -halfSpan + 2, bladeHalfH * 2 - 3, 6);
  ctx.fillRect(-bladeHalfH + 1.5, halfSpan - 8, bladeHalfH * 2 - 3, 6);

  // Center pivot hub
  ctx.fillStyle = "#334155";
  ctx.strokeStyle = "#f8fafc";
  ctx.lineWidth = 1.4;
  ctx.beginPath();
  ctx.arc(0, 0, 5.2, 0, Math.PI * 2);
  ctx.fill();
  ctx.stroke();

  ctx.restore();
}

function drawPortal(d: DominoRenderState, alpha = 1, interactive = false): void {
  const rx = d.width * 0.44;
  const ry = d.height * 0.48;
  const dir = (d.direction ?? 1) < 0 ? -1 : 1;
  const bounce = Math.max(0, Math.min(1, d.bounce ?? 0));
  const paired = d.pair_id !== null && d.pair_id !== undefined;
  const [cLight, cDark] = paired
    ? PORTAL_PAIR_COLORS[(d.pair_id ?? 0) % PORTAL_PAIR_COLORS.length]
    : ["#94a3b8", "#64748b"];
  const pulseScale = 1 + Math.sin(bounce * Math.PI) * 0.22;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);
  ctx.scale(pulseScale, pulseScale);

  // Soft vortex fill
  const grad = ctx.createRadialGradient(0, 0, 2, 0, 0, ry);
  grad.addColorStop(0, "rgba(255, 255, 255, 0.85)");
  grad.addColorStop(0.45, cLight);
  grad.addColorStop(1, cDark);

  ctx.shadowColor = paired ? cDark : "rgba(0,0,0,0.2)";
  ctx.shadowBlur = bounce > 0.05 ? 16 : 8;

  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
  ctx.globalAlpha = alpha * (paired ? 0.34 : 0.2);
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.globalAlpha = alpha;
  ctx.lineWidth = 2.4;
  ctx.strokeStyle = cDark;
  if (!paired) {
    ctx.setLineDash([4, 3]);
  }
  ctx.beginPath();
  ctx.ellipse(0, 0, rx, ry, 0, 0, Math.PI * 2);
  ctx.stroke();
  ctx.setLineDash([]);

  // Inner bright ring
  ctx.lineWidth = 1.1;
  ctx.strokeStyle = "rgba(255, 255, 255, 0.78)";
  ctx.beginPath();
  ctx.ellipse(0, 0, rx * 0.68, ry * 0.68, 0, 0, Math.PI * 2);
  ctx.stroke();

  // Exit direction chevron
  ctx.strokeStyle = "#ffffff";
  ctx.lineWidth = 1.6;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.beginPath();
  ctx.moveTo(-dir * 3.5, -4);
  ctx.lineTo(dir * 3.5, 0);
  ctx.lineTo(-dir * 3.5, 4);
  ctx.stroke();

  if (interactive) {
    ctx.strokeStyle = cDark;
    ctx.lineWidth = 1.4;
    ctx.beginPath();
    ctx.moveTo(dir * (rx + 2), 0);
    ctx.lineTo(dir * (rx + 12), 0);
    ctx.stroke();
  }

  ctx.restore();
}

function drawPortalLinks(items: DominoRenderState[]): void {
  const byPair = new Map<number, DominoRenderState[]>();
  for (const item of items) {
    if (item.kind !== "portal" || item.pair_id === null || item.pair_id === undefined) continue;
    const list = byPair.get(item.pair_id) ?? [];
    list.push(item);
    byPair.set(item.pair_id, list);
  }
  ctx.save();
  ctx.setLineDash([4, 5]);
  ctx.lineWidth = 1.25;
  for (const [pairId, portals] of byPair) {
    if (portals.length < 2) continue;
    const [, cDark] = PORTAL_PAIR_COLORS[pairId % PORTAL_PAIR_COLORS.length];
    ctx.strokeStyle = cDark;
    ctx.globalAlpha = 0.42;
    ctx.beginPath();
    ctx.moveTo(portals[0].x, portals[0].y);
    ctx.lineTo(portals[1].x, portals[1].y);
    ctx.stroke();
  }
  ctx.restore();
}

function drawGoalBell(d: DominoRenderState, alpha = 1): void {
  const hw = d.width * 0.5;
  const hh = d.height * 0.5;
  const bounce = Math.max(0, Math.min(1, d.bounce ?? 0));
  const sway = Math.sin(bounce * Math.PI * 5) * bounce * 0.28;

  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.translate(d.x, d.y);

  // Subtle acoustic ring wave when struck
  if (bounce > 0.04) {
    const waveR = 16 + (1 - bounce) * 26;
    ctx.save();
    ctx.strokeStyle = `rgba(245, 158, 11, ${(bounce * 0.72).toFixed(2)})`;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(0, -4, waveR, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
  }

  // Stand base & arch frame
  ctx.fillStyle = "#3f3f46";
  ctx.strokeStyle = "#18181b";
  ctx.lineWidth = 1;
  drawRoundedRect(ctx, -hw + 2, hh - 6, d.width - 4, 6, 2);
  ctx.fill();
  ctx.stroke();

  ctx.strokeStyle = "#52525b";
  ctx.lineWidth = 2.2;
  ctx.beginPath();
  ctx.moveTo(-hw + 6, hh - 6);
  ctx.lineTo(-hw + 6, -hh + 10);
  ctx.quadraticCurveTo(-hw + 6, -hh + 2, 0, -hh + 2);
  ctx.quadraticCurveTo(hw - 6, -hh + 2, hw - 6, -hh + 10);
  ctx.lineTo(hw - 6, hh - 6);
  ctx.stroke();

  // Swinging golden bell body suspended from arch top
  ctx.save();
  ctx.translate(0, -hh + 6);
  ctx.rotate(sway);

  ctx.shadowColor = bounce > 0.05 ? "rgba(245, 158, 11, 0.5)" : "rgba(0, 0, 0, 0.25)";
  ctx.shadowBlur = bounce > 0.05 ? 10 : 4;
  ctx.shadowOffsetY = 1.5;

  const grad = ctx.createLinearGradient(-10, 0, 10, 22);
  grad.addColorStop(0, "#fef3c7");
  grad.addColorStop(0.4, "#fbbf24");
  grad.addColorStop(1, "#b45309");

  ctx.beginPath();
  ctx.moveTo(0, 1);
  ctx.bezierCurveTo(7, 1, 8, 10, 11, 20);
  ctx.lineTo(-11, 20);
  ctx.bezierCurveTo(-8, 10, -7, 1, 0, 1);
  ctx.closePath();
  ctx.fillStyle = grad;
  ctx.fill();

  ctx.shadowBlur = 0;
  ctx.shadowOffsetY = 0;
  ctx.lineWidth = 1;
  ctx.strokeStyle = "#78350f";
  ctx.stroke();

  // Bell clapper
  ctx.fillStyle = "#78350f";
  ctx.beginPath();
  ctx.arc(0, 22, 2.6, 0, Math.PI * 2);
  ctx.fill();

  ctx.restore();
  ctx.restore();
}

function drawItem(d: DominoRenderState, alpha = 1, interactive = false): void {
  switch (d.kind) {
    case "marble":
      drawMarble(d, alpha);
      break;
    case "ramp":
      drawRamp(d, alpha);
      break;
    case "trampoline":
      drawTrampoline(d, alpha, interactive);
      break;
    case "seesaw":
      drawSeesaw(d, alpha);
      break;
    case "spinner":
      drawSpinner(d, alpha);
      break;
    case "portal":
      drawPortal(d, alpha, interactive);
      break;
    case "goal_bell":
      drawGoalBell(d, alpha);
      break;
    default:
      drawDominoTile(d, alpha);
      break;
  }
}

function drawTrajectoryArc(
  startX: number,
  startY: number,
  vx: number,
  vy: number,
  gravityPx: number,
  ledges: Ledge[]
): void {
  ctx.save();
  const steps = 22;
  const dt = 0.048;

  const origin = displayOrigin();
  const minX = origin.x - 10;
  const maxX = origin.x + window.innerWidth + 10;
  const maxY = origin.y + window.innerHeight + 10;

  for (let i = 1; i <= steps; i++) {
    const t = i * dt;
    const px = startX + vx * t;
    const py = startY + vy * t + 0.5 * gravityPx * t * t;
    if (py > maxY || px < minX || px > maxX) {
      break;
    }

    const currVy = vy + gravityPx * t;
    if (currVy > 0 && i > 2) {
      const hitLedge = ledges.some(
        (l) => px >= l.x1 && px <= l.x2 && py >= l.y - 4 && py <= l.y + 18
      );
      if (hitLedge) {
        ctx.fillStyle = "rgba(0, 122, 255, 0.72)";
        ctx.beginPath();
        ctx.arc(px, py, 3.6, 0, Math.PI * 2);
        ctx.fill();
        break;
      }
    }

    const fade = Math.max(0.14, 1 - i / (steps + 2));
    ctx.fillStyle = `rgba(0, 122, 255, ${(fade * 0.72).toFixed(2)})`;
    ctx.beginPath();
    ctx.arc(px, py, 2.3, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}

function drawTrajectoryPreview(preview: PreviewPlacement, frame: FramePayload): void {
  const kind = frame.selected_kind;
  const gravityPx = gravityPxPerSec2(frame.gravity);
  const dir = preview.direction;

  if (kind === "trampoline") {
    drawTrajectoryArc(
      preview.x,
      preview.y - 16,
      dir * TRAMPOLINE_LAUNCH_VX_PX,
      TRAMPOLINE_LAUNCH_VY_PX,
      gravityPx,
      frame.ledges
    );
    return;
  }

  if (kind === "ramp") {
    const halfW = PLACEABLE_SPECS.ramp.width * 0.5;
    const exitX = preview.x + dir * (halfW * Math.cos(RAMP_TILT_RAD));
    const exitY = preview.y + halfW * Math.sin(RAMP_TILT_RAD) - 10;
    const exitSpeed = 235;
    drawTrajectoryArc(
      exitX,
      exitY,
      dir * exitSpeed * Math.cos(RAMP_TILT_RAD),
      exitSpeed * Math.sin(RAMP_TILT_RAD),
      gravityPx,
      frame.ledges
    );
    return;
  }

  if (kind === "portal") {
    drawTrajectoryArc(
      preview.x + dir * 24,
      preview.y - 4,
      dir * PORTAL_EXIT_SPEED_PX,
      -48,
      gravityPx,
      frame.ledges
    );
    return;
  }

  if (kind === "marble") {
    const rollSpeed = 225;
    if (preview.ledge && !preview.ledge.is_screen_floor) {
      const edgeX = dir > 0 ? preview.ledge.x2 : preview.ledge.x1;
      ctx.save();
      ctx.strokeStyle = "rgba(0, 122, 255, 0.45)";
      ctx.lineWidth = 1.6;
      ctx.setLineDash([4, 4]);
      ctx.beginPath();
      ctx.moveTo(preview.x, preview.y);
      ctx.lineTo(edgeX, preview.y);
      ctx.stroke();
      ctx.restore();

      drawTrajectoryArc(edgeX, preview.y, dir * rollSpeed, 0, gravityPx, frame.ledges);
    } else {
      drawTrajectoryArc(preview.x, preview.y, dir * rollSpeed, 0, gravityPx, frame.ledges);
    }
  }
}

function drawWindowGuides(ledges: Ledge[]): void {
  ctx.save();
  for (const ledge of ledges) {
    ctx.beginPath();
    ctx.moveTo(ledge.x1, ledge.y);
    ctx.lineTo(ledge.x2, ledge.y);
    ctx.lineWidth = ledge.is_screen_floor ? 1.5 : 2;
    ctx.strokeStyle = ledge.is_screen_floor
      ? "rgba(142, 142, 147, 0.36)"
      : "rgba(0, 122, 255, 0.56)";
    ctx.lineCap = "round";
    ctx.stroke();

    if (!ledge.is_screen_floor) {
      ctx.strokeStyle = "rgba(0, 122, 255, 0.78)";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.moveTo(ledge.x1, ledge.y - 3);
      ctx.lineTo(ledge.x1, ledge.y + 3);
      ctx.moveTo(ledge.x2, ledge.y - 3);
      ctx.lineTo(ledge.x2, ledge.y + 3);
      ctx.stroke();
    }
  }
  ctx.restore();
}

function drawGhostPreview(frame: FramePayload): void {
  if (!frame.interactive || !pointer.inside) return;

  if (frame.erase_mode) {
    ctx.save();
    ctx.beginPath();
    ctx.arc(pointer.x, pointer.y, 24, 0, Math.PI * 2);
    ctx.fillStyle = "rgba(255, 59, 48, 0.14)";
    ctx.fill();
    ctx.lineWidth = 1.75;
    ctx.strokeStyle = "rgba(255, 59, 48, 0.85)";
    ctx.stroke();
    ctx.restore();
    return;
  }

  const preview = computePreviewPlacement(pointer.x, pointer.y, frame);
  if (!preview) return;

  drawTrajectoryPreview(preview, frame);

  const spec = PLACEABLE_SPECS[frame.selected_kind];
  drawItem(
    {
      id: 0,
      kind: frame.selected_kind,
      x: preview.x,
      y: preview.y,
      angle: preview.angle,
      width: spec.width,
      height: spec.height,
      direction: preview.direction,
      sleeping: true,
      bounce: 0,
    },
    0.58,
    true
  );
}

function updateAndDrawParticles(dt: number): void {
  for (let i = particles.length - 1; i >= 0; i--) {
    const p = particles[i];
    p.life += dt;
    if (p.life >= p.maxLife) {
      particles.splice(i, 1);
      continue;
    }
    p.vy += 320 * dt;
    p.x += p.vx * dt;
    p.y += p.vy * dt;
    const progress = 1 - p.life / p.maxLife;
    ctx.save();
    ctx.globalAlpha = progress * 0.9;
    ctx.fillStyle = p.color;
    ctx.beginPath();
    ctx.arc(p.x, p.y, p.size * progress, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }
}

function updateHud(frame: FramePayload): void {
  const lang = normalizeLanguage(frame.language);
  document.documentElement.lang = lang;
  const messages = getMessages(lang);

  hudEl.classList.toggle("visible", frame.interactive);
  hudEl.classList.toggle("erase", frame.erase_mode);
  const hotkeyMeta =
    TRIGGER_HOTKEY_META[frame.trigger_hotkey] ?? TRIGGER_HOTKEY_META.control_option;

  if (frame.erase_mode) {
    hudLabelEl.textContent = messages.hud.eraseMode;
    hudHintEl.textContent = messages.hud.eraseHint;
    return;
  }

  const spec = PLACEABLE_SPECS[frame.selected_kind];
  const itemLabel = messages.items[frame.selected_kind]?.hud ?? spec.label;
  const dir = (frame.placement_direction ?? 1) < 0 ? -1 : 1;
  const dirBadge = spec.supportsDirection ? (dir > 0 ? " →" : " ←") : "";
  hudLabelEl.textContent = `${itemLabel}${dirBadge}`;

  if (spec.supportsDirection) {
    hudHintEl.textContent = interpolate(messages.hud.hintDirectional, {
      eraseKey: hotkeyMeta.eraseKey,
    });
  } else if (isGadgetKind(frame.selected_kind)) {
    hudHintEl.textContent = interpolate(messages.hud.hintGadget, {
      eraseKey: hotkeyMeta.eraseKey,
    });
  } else {
    hudHintEl.textContent = interpolate(messages.hud.hintDomino, {
      eraseKey: hotkeyMeta.eraseKey,
    });
  }
}

let lastRenderTs = performance.now();

function renderLoop(ts: number): void {
  const dt = Math.min(0.05, (ts - lastRenderTs) / 1000);
  lastRenderTs = ts;

  const hasContent =
    Boolean(latestFrame?.interactive) ||
    (latestFrame?.dominoes.length ?? 0) > 0 ||
    particles.length > 0;

  if (!hasContent) {
    if (canvasDirty) {
      ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
      canvasDirty = false;
    }
    requestAnimationFrame(renderLoop);
    return;
  }

  canvasDirty = true;
  ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);

  const origin = displayOrigin();
  ctx.save();
  ctx.translate(-origin.x, -origin.y);

  if (latestFrame) {
    if (latestFrame.interactive && latestFrame.show_window_guides) {
      drawWindowGuides(latestFrame.ledges);
    }

    if (latestFrame.interactive) {
      drawPortalLinks(latestFrame.dominoes);
    }

    drawGhostPreview(latestFrame);

    for (const d of latestFrame.dominoes) {
      drawItem(d, 1, latestFrame.interactive);
    }
  }

  if (particles.length > 0) {
    updateAndDrawParticles(dt);
  }

  ctx.restore();

  requestAnimationFrame(renderLoop);
}

listen<FramePayload>("winmino:frame", (event) => {
  const frame = event.payload;
  const wasInteractive = latestFrame?.interactive ?? false;
  latestFrame = frame;
  if (wasInteractive && !frame.interactive) {
    resetInteractionState();
  }
  updateHud(frame);

  if (frame.domino_count === 0) {
    audio.resetMusicalScale();
    hideGoalToast();
  } else if (frame.run_stats && !frame.run_stats.goal_reached && lastGoalSeq > 0) {
    // Replay or reset occurred
    audio.resetMusicalScale();
    hideGoalToast();
  }

  if (frame.run_stats && frame.run_stats.goal_reached && frame.run_stats.goal_reached_seq !== lastGoalSeq) {
    lastGoalSeq = frame.run_stats.goal_reached_seq;
    showGoalToast(frame);
  }

  const soundMode = frame.sound_mode ?? "realistic";
  for (const clack of frame.clacks) {
    if (clack.kind === "goal_bell") {
      spawnGoalConfetti(clack.x, clack.y);
    } else {
      spawnImpactParticles(clack.x, clack.y, clack.intensity, clack.kind);
    }
    if (frame.sound_enabled) {
      audio.playClack(clack.kind, clack.intensity, frame.sound_volume, soundMode);
    }
  }
}).catch(() => {});

requestAnimationFrame(renderLoop);
