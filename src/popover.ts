import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  applyDocumentTranslations,
  DEFAULT_LANGUAGE,
  formatStatusLine,
  getMessages,
  interpolate,
  normalizeLanguage,
} from "./i18n";
import { initSystemThemeSync } from "./theme";
import { createUpdaterController, type UpdateState } from "./updater";
import {
  isGadgetKind,
  PLACEABLE_SPECS,
  type AppLanguage,
  type GravityPreset,
  type PlaceableKind,
  type SoundMode,
  type TriggerHotkey,
  type UiStatus,
  type WindowMotionMode,
} from "./types";

const statusLine = document.getElementById("status-line") as HTMLParagraphElement;
const simStatus = document.getElementById("sim-status") as HTMLDivElement;
const simBadge = document.getElementById("sim-badge") as HTMLSpanElement;
const tabBtns = Array.from(
  document.querySelectorAll<HTMLButtonElement>("#palette-tabs button")
);
const panelDomino = document.getElementById("panel-domino") as HTMLDivElement;
const panelGadget = document.getElementById("panel-gadget") as HTMLDivElement;
const swatchBtns = Array.from(document.querySelectorAll<HTMLButtonElement>(".swatch-btn"));
const btnDirection = document.getElementById("btn-direction") as HTMLButtonElement;
const dirArrow = document.getElementById("dir-arrow") as HTMLSpanElement;
const btnPlacement = document.getElementById("btn-placement") as HTMLButtonElement;
const btnKnock = document.getElementById("btn-knock") as HTMLButtonElement;
const btnReplay = document.getElementById("btn-replay") as HTMLButtonElement;
const btnClear = document.getElementById("btn-clear") as HTMLButtonElement;
const btnAutoFill = document.getElementById("btn-auto-fill") as HTMLButtonElement;
const btnCopyCourse = document.getElementById("btn-copy-course") as HTMLButtonElement;
const btnPasteCourse = document.getElementById("btn-paste-course") as HTMLButtonElement;
const selHotkey = document.getElementById("sel-hotkey") as HTMLSelectElement;
const gravityBtns = Array.from(
  document.querySelectorAll<HTMLButtonElement>("#gravity-seg button")
);
const motionBtns = Array.from(
  document.querySelectorAll<HTMLButtonElement>("#motion-seg button")
);
const chkSound = document.getElementById("chk-sound") as HTMLInputElement;
const rngVolume = document.getElementById("rng-volume") as HTMLInputElement;
const soundModeBtns = Array.from(
  document.querySelectorAll<HTMLButtonElement>("#sound-mode-seg button")
);
const chkAutoSlowMo = document.getElementById("chk-auto-slowmo") as HTMLInputElement;
const chkGuides = document.getElementById("chk-guides") as HTMLInputElement;
const webhookPortTag = document.getElementById("webhook-port-tag") as HTMLSpanElement;
const btnCopyWebhook = document.getElementById("btn-copy-webhook") as HTMLButtonElement;
const chkWebhook = document.getElementById("chk-webhook") as HTMLInputElement;
const languageBtns = Array.from(
  document.querySelectorAll<HTMLButtonElement>("#language-seg button")
);
const appVersionEl = document.getElementById("app-version") as HTMLSpanElement;
const btnUpdate = document.getElementById("btn-update") as HTMLButtonElement;
const shortcutHint = document.getElementById("shortcut-hint") as HTMLSpanElement;
const btnQuit = document.getElementById("btn-quit") as HTMLButtonElement;

let currentStatus: UiStatus | null = null;
let currentLanguage: AppLanguage = DEFAULT_LANGUAGE;
let userSwitchedTab = false;
let draggingVolume = false;

initSystemThemeSync();
applyDocumentTranslations(currentLanguage);

function renderUpdateState(state: UpdateState): void {
  const copy = getMessages(currentLanguage).updater;
  btnUpdate.className = "update-btn";
  btnUpdate.disabled = false;
  btnUpdate.removeAttribute("title");

  switch (state.status) {
    case "idle":
      btnUpdate.textContent = copy.check;
      break;
    case "checking":
      btnUpdate.textContent = copy.checking;
      btnUpdate.disabled = true;
      break;
    case "up_to_date":
      btnUpdate.textContent = copy.upToDate;
      btnUpdate.classList.add("muted");
      break;
    case "unconfigured":
      btnUpdate.textContent = copy.unconfigured;
      btnUpdate.classList.add("muted");
      btnUpdate.title = copy.unconfiguredTitle;
      break;
    case "available":
      btnUpdate.textContent = interpolate(copy.install, { version: state.version });
      btnUpdate.classList.add("available");
      btnUpdate.title = interpolate(copy.installTitle, { version: state.version });
      break;
    case "downloading":
      btnUpdate.textContent =
        state.percent !== null
          ? interpolate(copy.downloadingPercent, { percent: state.percent })
          : copy.downloading;
      btnUpdate.classList.add("progress");
      btnUpdate.disabled = true;
      break;
    case "installing":
      btnUpdate.textContent = copy.installing;
      btnUpdate.classList.add("progress");
      btnUpdate.disabled = true;
      break;
    case "error":
      btnUpdate.textContent = copy.retry;
      btnUpdate.classList.add("error");
      btnUpdate.title = state.message;
      break;
  }
}

const updater = createUpdaterController(renderUpdateState);
renderUpdateState(updater.getState());

void updater.getCurrentVersion().then((version) => {
  appVersionEl.textContent = `v${version}`;
});

window.setTimeout(() => {
  void updater.checkForUpdates({ silent: true });
}, 5_000);

function setTab(tab: "domino" | "gadget"): void {
  panelDomino.hidden = tab !== "domino";
  panelGadget.hidden = tab !== "gadget";
  for (const btn of tabBtns) {
    const active = btn.dataset.tab === tab;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-selected", String(active));
  }
}

function applyStatus(status: UiStatus): void {
  currentStatus = status;
  const lang = normalizeLanguage(status.settings.language);
  if (lang !== currentLanguage) {
    currentLanguage = lang;
    applyDocumentTranslations(lang);
    renderUpdateState(updater.getState());
  }
  const messages = getMessages(lang);

  statusLine.textContent = formatStatusLine(lang, status.domino_count, status.window_count);

  if (status.active_simulation) {
    simBadge.textContent = messages.status.running;
    simStatus.className = "status-indicator running";
  } else if (status.settings.placement_mode) {
    simBadge.textContent = messages.status.placing;
    simStatus.className = "status-indicator placing";
  } else {
    simBadge.textContent = messages.status.idle;
    simStatus.className = "status-indicator";
  }

  const selectedKind = status.settings.selected_kind;
  if (!userSwitchedTab) {
    setTab(isGadgetKind(selectedKind) ? "gadget" : "domino");
  }

  for (const btn of swatchBtns) {
    const active = btn.dataset.kind === selectedKind;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-pressed", String(active));
  }

  const spec = PLACEABLE_SPECS[selectedKind];
  btnDirection.hidden = !spec.supportsDirection;
  const dir = status.placement_direction ?? 1;
  dirArrow.textContent = dir >= 0 ? "→" : "←";
  btnDirection.setAttribute(
    "aria-label",
    interpolate(messages.direction.ariaLabel, {
      direction: dir >= 0 ? messages.direction.right : messages.direction.left,
    })
  );

  btnPlacement.textContent = status.settings.placement_mode
    ? messages.actions.exitPlaceMode
    : messages.actions.placeMode;
  btnPlacement.classList.toggle("active", status.settings.placement_mode);
  btnPlacement.setAttribute("aria-pressed", String(status.settings.placement_mode));
  btnKnock.disabled = status.domino_count === 0;
  btnReplay.disabled = !status.can_replay;
  btnClear.disabled = status.domino_count === 0;
  btnCopyCourse.disabled = status.domino_count === 0;

  const hotkey = status.settings.trigger_hotkey ?? "control_option";
  selHotkey.value = hotkey;
  const hotkeyCopy = messages.hotkeys[hotkey] ?? messages.hotkeys.control_option;
  shortcutHint.textContent = hotkeyCopy.footerHint;

  for (const btn of gravityBtns) {
    btn.classList.toggle("active", btn.dataset.gravity === status.settings.gravity);
  }

  for (const btn of motionBtns) {
    btn.classList.toggle("active", btn.dataset.motion === status.settings.window_motion);
  }

  for (const btn of languageBtns) {
    const active = btn.dataset.lang === lang;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-pressed", String(active));
  }

  chkSound.checked = status.settings.sound_enabled;
  if (!draggingVolume) {
    rngVolume.value = String(Math.round(status.settings.sound_volume * 100));
  }
  rngVolume.disabled = !status.settings.sound_enabled;

  const soundMode: SoundMode = status.settings.sound_mode ?? "realistic";
  for (const btn of soundModeBtns) {
    const active = btn.dataset.soundMode === soundMode;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-pressed", String(active));
  }

  chkAutoSlowMo.checked = status.settings.auto_slow_mo ?? true;
  chkGuides.checked = status.settings.show_window_guides;

  const webhookPort = status.settings.webhook_port ?? 47821;
  const webhookEnabled = status.settings.webhook_enabled ?? true;
  chkWebhook.checked = webhookEnabled;
  webhookPortTag.textContent = `:${webhookPort}`;
  btnCopyWebhook.disabled = !webhookEnabled;
}

function flashButtonLabel(
  btn: HTMLButtonElement,
  tempText: string,
  restoreText: () => string,
  durationMs = 1400
): void {
  btn.textContent = tempText;
  window.setTimeout(() => {
    btn.textContent = restoreText();
  }, durationMs);
}

for (const btn of tabBtns) {
  btn.addEventListener("click", () => {
    const tab = btn.dataset.tab === "gadget" ? "gadget" : "domino";
    userSwitchedTab = true;
    setTab(tab);
  });
}

for (const btn of swatchBtns) {
  btn.addEventListener("click", async () => {
    const kind = btn.dataset.kind as PlaceableKind;
    userSwitchedTab = false;
    const status = await invoke<UiStatus>("set_domino_kind", { kind });
    applyStatus(status);
  });
}

btnDirection.addEventListener("click", async () => {
  const status = await invoke<UiStatus>("flip_placement_direction");
  applyStatus(status);
});

btnPlacement.addEventListener("click", async () => {
  const next = !(currentStatus?.settings.placement_mode ?? false);
  const status = await invoke<UiStatus>("set_placement_mode", { enabled: next });
  applyStatus(status);
});

btnKnock.addEventListener("click", async () => {
  await invoke<boolean>("knock_first");
});

btnReplay.addEventListener("click", async () => {
  await invoke<boolean>("replay");
});

btnClear.addEventListener("click", async () => {
  const status = await invoke<UiStatus>("clear_all");
  applyStatus(status);
});

btnAutoFill.addEventListener("click", async () => {
  const status = await invoke<UiStatus>("auto_fill_ledges");
  applyStatus(status);
});

btnCopyCourse.addEventListener("click", async () => {
  const copy = getMessages(currentLanguage).actions;
  try {
    const json = await invoke<string>("export_course");
    await navigator.clipboard.writeText(json);
    flashButtonLabel(btnCopyCourse, copy.copied, () => getMessages(currentLanguage).actions.copyCourse);
  } catch {
    flashButtonLabel(btnCopyCourse, copy.invalid, () => getMessages(currentLanguage).actions.copyCourse);
  }
});

btnPasteCourse.addEventListener("click", async () => {
  const copy = getMessages(currentLanguage).actions;
  try {
    const json = await navigator.clipboard.readText();
    const status = await invoke<UiStatus>("import_course", { json });
    applyStatus(status);
    flashButtonLabel(btnPasteCourse, copy.loaded, () => getMessages(currentLanguage).actions.pasteCourse);
  } catch {
    flashButtonLabel(btnPasteCourse, copy.invalid, () => getMessages(currentLanguage).actions.pasteCourse);
  }
});

selHotkey.addEventListener("change", async () => {
  const hotkey = selHotkey.value as TriggerHotkey;
  const status = await invoke<UiStatus>("set_trigger_hotkey", { hotkey });
  applyStatus(status);
});

for (const btn of gravityBtns) {
  btn.addEventListener("click", async () => {
    const gravity = btn.dataset.gravity as GravityPreset;
    const status = await invoke<UiStatus>("set_gravity", { gravity });
    applyStatus(status);
  });
}

for (const btn of motionBtns) {
  btn.addEventListener("click", async () => {
    const mode = btn.dataset.motion as WindowMotionMode;
    const status = await invoke<UiStatus>("set_window_motion", { mode });
    applyStatus(status);
  });
}

async function syncSound(): Promise<void> {
  const enabled = chkSound.checked;
  const volume = Number(rngVolume.value) / 100;
  try {
    const status = await invoke<UiStatus>("set_sound", { enabled, volume });
    applyStatus(status);
  } catch {
    // Ignore transient IPC errors
  }
}

chkSound.addEventListener("change", () => void syncSound());
rngVolume.addEventListener("pointerdown", () => {
  draggingVolume = true;
});
window.addEventListener("pointerup", () => {
  draggingVolume = false;
});
rngVolume.addEventListener("input", () => void syncSound());
rngVolume.addEventListener("change", () => {
  draggingVolume = false;
  void syncSound();
});

window.addEventListener("blur", () => {
  userSwitchedTab = false;
  draggingVolume = false;
});

chkGuides.addEventListener("change", async () => {
  const status = await invoke<UiStatus>("set_show_guides", { show: chkGuides.checked });
  applyStatus(status);
});

for (const btn of soundModeBtns) {
  btn.addEventListener("click", async () => {
    const mode = (btn.dataset.soundMode === "musical" ? "musical" : "realistic") as SoundMode;
    const status = await invoke<UiStatus>("set_sound_mode", { mode });
    applyStatus(status);
  });
}

chkAutoSlowMo.addEventListener("change", async () => {
  const status = await invoke<UiStatus>("set_auto_slow_mo", { enabled: chkAutoSlowMo.checked });
  applyStatus(status);
});

chkWebhook.addEventListener("change", async () => {
  const status = await invoke<UiStatus>("set_webhook_enabled", { enabled: chkWebhook.checked });
  applyStatus(status);
});

btnCopyWebhook.addEventListener("click", async () => {
  const port = currentStatus?.settings.webhook_port ?? 47821;
  const cmd = `curl -s -X POST "http://127.0.0.1:${port}/trigger?auto=1"`;
  const prefsCopy = getMessages(currentLanguage).prefs;
  try {
    await navigator.clipboard.writeText(cmd);
    flashButtonLabel(
      btnCopyWebhook,
      prefsCopy.webhookCopied,
      () => getMessages(currentLanguage).prefs.webhookCopy
    );
  } catch {
    // Ignore clipboard rejection
  }
});

for (const btn of languageBtns) {
  btn.addEventListener("click", async () => {
    const language = normalizeLanguage(btn.dataset.lang);
    const status = await invoke<UiStatus>("set_language", { language });
    applyStatus(status);
  });
}

btnUpdate.addEventListener("click", () => {
  const current = updater.getState();
  if (current.status === "available") {
    void updater.installAvailableUpdate();
  } else {
    void updater.checkForUpdates({ silent: false });
  }
});

btnQuit.addEventListener("click", () => {
  void invoke("quit_app");
});

void listen<UiStatus>("winmino:status", (event) => {
  applyStatus(event.payload);
});

void invoke<UiStatus>("get_status").then(applyStatus);
