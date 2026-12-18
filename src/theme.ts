import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { SystemTheme } from "./types";

function normalizeTheme(theme: string | null | undefined): SystemTheme {
  return theme === "dark" ? "dark" : "light";
}

function applyTheme(theme: SystemTheme): void {
  document.documentElement.dataset.theme = theme;
}

export function initSystemThemeSync(): void {
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  applyTheme(media.matches ? "dark" : "light");

  const syncFromBackend = (): void => {
    void invoke<SystemTheme>("get_system_theme")
      .then((theme) => applyTheme(normalizeTheme(theme)))
      .catch(() => {
        applyTheme(media.matches ? "dark" : "light");
      });
  };

  syncFromBackend();

  void listen<SystemTheme>("winmino:theme", (event) => {
    applyTheme(normalizeTheme(event.payload));
  }).catch(() => {});

  const currentWindow = getCurrentWindow();
  void currentWindow
    .onThemeChanged(({ payload }) => {
      applyTheme(normalizeTheme(payload));
    })
    .catch(() => {});

  media.addEventListener("change", (event) => {
    applyTheme(event.matches ? "dark" : "light");
    syncFromBackend();
  });

  window.addEventListener("focus", syncFromBackend);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) {
      syncFromBackend();
    }
  });
}
