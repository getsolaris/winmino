import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type DownloadEvent, type Update } from "@tauri-apps/plugin-updater";

export type UpdateState =
  | { status: "idle" }
  | { status: "checking" }
  | { status: "up_to_date" }
  | { status: "unconfigured" }
  | { status: "available"; version: string; body?: string }
  | { status: "downloading"; version: string; percent: number | null }
  | { status: "installing"; version: string }
  | { status: "error"; message: string };

export interface UpdaterController {
  getState(): UpdateState;
  getCurrentVersion(): Promise<string>;
  checkForUpdates(options?: { silent?: boolean }): Promise<void>;
  installAvailableUpdate(): Promise<void>;
  dispose(): Promise<void>;
}

const CHECK_TIMEOUT_MS = 15_000;
const UP_TO_DATE_RESET_MS = 4_000;

function formatErrorMessage(err: unknown): string {
  if (err instanceof Error && err.message.trim().length > 0) {
    return err.message;
  }
  if (typeof err === "string" && err.trim().length > 0) {
    return err;
  }
  return "Unknown update error";
}

export function createUpdaterController(
  onChange: (state: UpdateState) => void
): UpdaterController {
  let state: UpdateState = { status: "idle" };
  let pendingUpdate: Update | null = null;
  let busy = false;
  let resetTimer: number | null = null;

  function clearResetTimer(): void {
    if (resetTimer !== null) {
      window.clearTimeout(resetTimer);
      resetTimer = null;
    }
  }

  function setState(next: UpdateState): void {
    state = next;
    onChange(next);
  }

  async function releasePendingUpdate(): Promise<void> {
    if (!pendingUpdate) return;
    const toClose = pendingUpdate;
    pendingUpdate = null;
    try {
      await toClose.close();
    } catch {
      // Ignore cleanup errors for already-closed resources
    }
  }

  async function getCurrentVersion(): Promise<string> {
    try {
      return await getVersion();
    } catch {
      return "0.1.0";
    }
  }

  async function checkForUpdates(options?: { silent?: boolean }): Promise<void> {
    const silent = options?.silent ?? false;
    if (busy) return;

    clearResetTimer();
    busy = true;

    try {
      const configured = await invoke<boolean>("is_updater_configured");
      if (!configured) {
        if (!silent) {
          setState({ status: "unconfigured" });
        }
        return;
      }

      if (!silent) {
        setState({ status: "checking" });
      }

      const update = await check({ timeout: CHECK_TIMEOUT_MS });
      await releasePendingUpdate();

      if (update) {
        pendingUpdate = update;
        setState({
          status: "available",
          version: update.version,
          body: update.body,
        });
      } else if (!silent) {
        setState({ status: "up_to_date" });
        resetTimer = window.setTimeout(() => {
          if (state.status === "up_to_date") {
            setState({ status: "idle" });
          }
        }, UP_TO_DATE_RESET_MS);
      }
    } catch (err) {
      if (!silent) {
        setState({ status: "error", message: formatErrorMessage(err) });
      }
    } finally {
      busy = false;
    }
  }

  async function installAvailableUpdate(): Promise<void> {
    if (busy || !pendingUpdate) return;

    clearResetTimer();
    busy = true;
    const update = pendingUpdate;
    const version = update.version;
    let totalBytes = 0;
    let downloadedBytes = 0;

    setState({ status: "downloading", version, percent: null });

    try {
      await update.downloadAndInstall((event: DownloadEvent) => {
        if (event.event === "Started") {
          totalBytes = event.data.contentLength ?? 0;
          downloadedBytes = 0;
          setState({
            status: "downloading",
            version,
            percent: totalBytes > 0 ? 0 : null,
          });
        } else if (event.event === "Progress") {
          downloadedBytes += event.data.chunkLength;
          const percent =
            totalBytes > 0
              ? Math.min(100, Math.round((downloadedBytes / totalBytes) * 100))
              : null;
          setState({ status: "downloading", version, percent });
        } else if (event.event === "Finished") {
          setState({ status: "installing", version });
        }
      });

      pendingUpdate = null;
      setState({ status: "installing", version });
      await relaunch();
    } catch (err) {
      setState({ status: "error", message: formatErrorMessage(err) });
    } finally {
      busy = false;
    }
  }

  async function dispose(): Promise<void> {
    clearResetTimer();
    await releasePendingUpdate();
  }

  return {
    getState: () => state,
    getCurrentVersion,
    checkForUpdates,
    installAvailableUpdate,
    dispose,
  };
}
