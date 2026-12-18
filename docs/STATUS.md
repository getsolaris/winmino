# Winmino Project Status

Canonical owner for current health, verified baselines, known blockers, next milestones, and the intentional-removal **Delete-Zone**.

- For codebase navigation, see `README.md`.
- For durable decisions and removal rationale, see `docs/DECISIONS.md`.

---

## Health & Verification Baseline

Last verified: `2026-12-18` (macOS primary target)

| Check | Status | Evidence |
| --- | --- | --- |
| `cargo test --manifest-path src-tauri/Cargo.toml` | **PASS** | 34 / 34 unit tests (lib 1, models 3, platform 4, settings 4, window_tracker 5, physics 15, webhook 2) |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | **PASS** | 0 warnings |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | **PASS** | Clean formatting |
| `npx tsc --noEmit && pnpm build` | **PASS** | 0 type errors, Vite bundle built cleanly |
| GitHub Actions `CI` & `Release` (`macos-latest`, `windows-latest`) | **PASS** | `CI` green on `main` (`ef573f2`); `Release` built & published `Winmino v0.1.0` (macOS arm64/x64 + Windows x64) |
| Windows runtime (`platform/windows.rs`) | **UNVERIFIED ON HOST** | Compiles, lints, and passes unit tests in Windows CI; live HiDPI/DWM runtime behavior not yet tested on a Windows host |

### Shipped Capabilities (`v0.1.0`)
- Transparent multi-monitor click-through overlay with CoreGraphics / Windows virtual-desktop union (`display_origin_x`/`y` offset), live display hot-plug auto-resize, Z-order clipping, Windows `GetDpiForSystem()` HiDPI scaling + `DWMWA_CLOAKED` filtering, and unfocused backend `R` key polling.
- Configurable placement trigger hotkey (`⌃⌥` default, `⌥`, `⌃⇧`, `⌘⌥`, `⌘⇧D` toggle-only) with conflict-free erase modifier and JSON persistence in app data dir.
- Native macOS menubar popover (`NSVisualEffectView` `Effect::Popover` vibrancy, `data-theme` + `prefers-color-scheme` live system light/dark sync, templated animated tray icon across all states, 2-tab domino/gadget swatch picker, JSON EN/KO i18n defaulting to English) and minimal overlay HUD.
- 3 domino types (`Classic`, `HeavySteel`, `LightNeon`) + 7 Rube Goldberg physics gadgets (`Marble`, `Ramp`, `Trampoline`, `Seesaw`, `Spinner`, `Portal`, `GoalBell`), direction flip (`R` / wheel), parabolic trajectory preview, procedural Web Audio sounds (`Realistic` + `♪ Musical` C-major pentatonic mode), Auto Slow-Mo highlights, Goal Bell completion banner + confetti, and unified Snapshot/Replay.
- One-click **Auto-Fill** multi-window course layout, normalized **Course JSON** clipboard export/import, and a loopback **Trigger Webhook** (`127.0.0.1:47821`, `POST /trigger?auto=1`, `/auto`, `/replay`, `/clear`, `GET /status`, `/health`, with `Origin` CSRF guard) for AI agent / build completion cascades.
- GitHub Actions CI (`ci.yml`) & multi-OS Release (`release.yml`: macOS Apple Silicon/Intel + Windows x64) with `tauri-plugin-updater` / `tauri-plugin-process` in-app auto-updates (`src/updater.ts`, `scripts/release.mjs`, `docs/RELEASE.md`); `v0.1.0` published as latest GitHub Release.

---

## Known Blockers & Open Gaps

| Area | Severity | Current Limitation | Next Action |
| --- | --- | --- | --- |
| Windows live host verification | Medium (Windows only) | `platform/windows.rs` implements `GetDpiForSystem()` HiDPI scaling, `DWMWA_CLOAKED` filtering, virtual-screen multi-monitor bounds, and `VK_R` polling (all compiling/linting cleanly in CI with unit-tested math helpers), but interactive multi-DPI behavior on a physical Windows host has not yet been manually validated. | Smoke-test on a physical Windows 11 multi-monitor HiDPI machine (mixed 100% / 150% scaling). |

---

## Delete-Zone (Do Not Recreate)

Paths, APIs, and design patterns intentionally retired or removed. Do not reintroduce them without a new dated entry in `docs/DECISIONS.md`.

| Path or Concept | Why Removed / Retired | Replacement | Revisit Condition |
| --- | --- | --- | --- |
| `NEXT_SESSION.md` | One-off session checklist drifted from live status once v0.2 completed | `docs/STATUS.md` (Status) + `docs/DECISIONS.md` (History) | Do not recreate; track active work and blockers in `docs/STATUS.md` |
| Dark-navy glassmorphism / neon pill popover (`popover.html`, `src/popover.css`) and emerald neon window guides (`src/overlay.ts`) | Looked like generic AI-generated UI rather than native macOS | `prefers-color-scheme` system palette, hairline dividers, macOS blue accent (`#007aff` / `#0a84ff`) | Only via explicit design system ADR in `docs/DECISIONS.md` |
| `Option`-only (`⌥`) default trigger hotkey | Frequently collided with macOS special-character typing and app shortcuts | `TriggerHotkey::ControlOption` (`⌃⌥`) default (`OptionOnly` remains selectable in popover) | Only if user telemetry/feedback requires changing default |
| `DominoKind`-only physics placement & render structs (`DominoBlueprint`, `place_domino` as primary IPC path) | Blocked Rube Goldberg gadgets (`Marble`, `Ramp`, `Trampoline`, `Seesaw`) | Unified `PlaceableKind`, `ItemBlueprint`, `PhysicsWorld::place_item` | Never; keep `PlaceableKind` as single canonical placeable enum |
| `⌘Z` / Undo shortcut and undo stack | High collision risk with host apps' Undo on macOS; intentionally excluded per user preference | Direct `Erase` (`⇧` / `⌥`), `Replay` (`⌘⇧R`), and `Clear All` (`⌘⇧C`) | Only via explicit user request with a non-colliding UX |
