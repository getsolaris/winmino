# Winmino Project Status

Canonical owner for current health, verified baselines, known blockers, next milestones, and the intentional-removal **Delete-Zone**.

- For codebase navigation, see `README.md`.
- For durable decisions and removal rationale, see `docs/DECISIONS.md`.

---

## Health & Verification Baseline

Last verified: `2026-12-18` (macOS primary target)

| Check | Status | Evidence |
| --- | --- | --- |
| `cargo test --manifest-path src-tauri/Cargo.toml` | **PASS** | 25 / 25 unit tests (lib 1, models 3, platform 2, settings 4, window_tracker 5, physics 10) |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | **PASS** | 0 warnings |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | **PASS** | Clean formatting |
| `npx tsc --noEmit && pnpm build` | **PASS** | 0 type errors, Vite bundle built cleanly |
| Windows target (`platform/windows.rs`) | **UNVERIFIED ON HOST** | Statically reviewed only; not compiled on macOS host |

### Shipped Capabilities (v0.2)
- Transparent macOS click-through overlay with CoreGraphics window ledge detection and Z-order clipping.
- Configurable placement trigger hotkey (`⌃⌥` default, `⌥`, `⌃⇧`, `⌘⌥`, `⌘⇧D` toggle-only) with conflict-free erase modifier and JSON persistence in app data dir.
- Native macOS menubar popover (`data-theme` + `prefers-color-scheme` live system light/dark sync, templated animated tray icon across all states, 2-tab domino/gadget swatch picker, JSON EN/KO i18n defaulting to English) and minimal overlay HUD.
- 3 domino types (`Classic`, `HeavySteel`, `LightNeon`) + 4 Rube Goldberg physics gadgets (`Marble`, `Ramp`, `Trampoline`, `Seesaw`), direction flip (`R` / wheel), parabolic trajectory preview, procedural Web Audio sounds, and unified Snapshot/Replay.
- GitHub Actions CI (`ci.yml`) & multi-OS Release (`release.yml`: macOS Apple Silicon/Intel + Windows x64) with `tauri-plugin-updater` / `tauri-plugin-process` in-app auto-updates (`src/updater.ts`, `scripts/release.mjs`, `docs/RELEASE.md`).

---

## Known Blockers & Open Gaps

| Area | Severity | Current Limitation | Next Action |
| --- | --- | --- | --- |
| Windows HiDPI & cloaked windows | High (Windows only) | `platform/windows.rs` reads physical pixels from `DwmGetWindowAttribute` / `GetSystemMetrics` without dividing by display scale factor and does not filter `DWMWA_CLOAKED` UWP/other-desktop windows. | Divide bounds by monitor DPI scale and filter `DWMWA_CLOAKED` when validating on a Windows host. |
| Overlay `R` key focus on macOS | Medium | `overlay` window has `"focus": false` in `src-tauri/tauri.conf.json`, so `window.addEventListener("keydown")` in `src/overlay.ts` only fires if the overlay webview has focus. Mouse wheel and popover `→/←` button always work. | Add a backend key poll or global shortcut / click-to-focus option if keyboard `R` must work while unfocused. |
| Standalone WebView vibrancy | Low | CSS `backdrop-filter` in `src/popover.css` and `index.html` blurs internal DOM only, not desktop windows behind the Tauri WebView. | Wire `window-vibrancy` / `NSVisualEffectView` if true desktop translucency is desired. |
| Display hot-plug resize | Low | `configure_overlay_window` in `src-tauri/src/lib.rs` runs only at startup; display resolution changes require restart. | Re-apply overlay bounds in `spawn_simulation_loop` when `primary_display_bounds()` changes. |
| Repository VCS & updater signing key | Resolved | Git initialized on `main` (`getsolaris/winmino`), updater `pubkey` configured in `src-tauri/tauri.conf.json`, and `TAURI_SIGNING_PRIVATE_KEY` registered in GitHub Actions Secrets. | Cut releases via `pnpm release <version>` and `git push origin main --follow-tags`. |

---

## Delete-Zone (Do Not Recreate)

Paths, APIs, and design patterns intentionally retired or removed. Do not reintroduce them without a new dated entry in `docs/DECISIONS.md`.

| Path or Concept | Why Removed / Retired | Replacement | Revisit Condition |
| --- | --- | --- | --- |
| `NEXT_SESSION.md` | One-off session checklist drifted from live status once v0.2 completed | `docs/STATUS.md` (Status) + `docs/DECISIONS.md` (History) | Do not recreate; track active work and blockers in `docs/STATUS.md` |
| Dark-navy glassmorphism / neon pill popover (`popover.html`, `src/popover.css`) and emerald neon window guides (`src/overlay.ts`) | Looked like generic AI-generated UI rather than native macOS | `prefers-color-scheme` system palette, hairline dividers, macOS blue accent (`#007aff` / `#0a84ff`) | Only via explicit design system ADR in `docs/DECISIONS.md` |
| `Option`-only (`⌥`) default trigger hotkey | Frequently collided with macOS special-character typing and app shortcuts | `TriggerHotkey::ControlOption` (`⌃⌥`) default (`OptionOnly` remains selectable in popover) | Only if user telemetry/feedback requires changing default |
| `DominoKind`-only physics placement & render structs (`DominoBlueprint`, `place_domino` as primary IPC path) | Blocked Rube Goldberg gadgets (`Marble`, `Ramp`, `Trampoline`, `Seesaw`) | Unified `PlaceableKind`, `ItemBlueprint`, `PhysicsWorld::place_item` | Never; keep `PlaceableKind` as single canonical placeable enum |
