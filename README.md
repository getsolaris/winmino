<p align="center">
  <img src="./assets/readme-banner.jpg" alt="Winmino — Desktop Window Dominoes" width="100%" />
</p>

<h1 align="center">Winmino</h1>

<p align="center">
  <strong>English</strong> · <a href="./README.ko.md">한국어</a>
</p>

<p align="center">
  <strong>Desktop Window Dominoes</strong> — Place 2D physics dominoes and Rube Goldberg gadgets directly on top of your open desktop windows and watch them cascade across your screen.<br />
  <sub><em>Bored waiting for your AI agent or build to finish? Give it a try whenever you're bored staring at <code>Thinking...</code></em></sub>
</p>

<p align="center">
  <a href="https://github.com/getsolaris/winmino/releases/latest"><img src="https://img.shields.io/github/v/release/getsolaris/winmino?style=flat-square&color=0EA5E9" alt="Latest Release" /></a>
  <a href="https://github.com/getsolaris/winmino/releases"><img src="https://img.shields.io/github/downloads/getsolaris/winmino/total?style=flat-square&color=6366F1" alt="Downloads" /></a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-111827?style=flat-square&logo=apple&logoColor=white" alt="macOS and Windows" />
  <img src="https://img.shields.io/badge/Tauri-2.x-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust-Rapier2D-DEA584?style=flat-square&logo=rust&logoColor=black" alt="Rust + Rapier2D" />
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-22C55E?style=flat-square" alt="MIT License" /></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> ·
  <a href="#demo">Demo</a> ·
  <a href="#features">Features</a> ·
  <a href="#controls--shortcuts">Controls</a> ·
  <a href="#how-it-works">How It Works</a> ·
  <a href="#build-from-source">Build from Source</a>
</p>

---

## Demo

<p align="center">
  <img src="./assets/demo.gif" alt="Winmino multi-window domino & Rube Goldberg cascade demo" width="100%" />
</p>

<p align="center">
  <sub>Multi-window Rapier2D physics cascade across 4 desktop windows + instant <code>⌘⇧R</code> Replay + <code>Inertia</code> window drag — <a href="./assets/demo.mp4">HD 1080p MP4 with sound (60fps)</a></sub>
</p>

---

## Download

Grab the latest prebuilt installer from [**GitHub Releases**](https://github.com/getsolaris/winmino/releases/latest) — lightweight native binary (~3–7 MB) with built-in auto-updates.

| Platform | Installer | Notes |
| --- | --- | --- |
| **macOS (Apple Silicon / M1–M4)** | [`Winmino_*_aarch64.dmg`](https://github.com/getsolaris/winmino/releases/latest) | ~7.1 MB · Signed & notarized |
| **macOS (Intel)** | [`Winmino_*_x64.dmg`](https://github.com/getsolaris/winmino/releases/latest) | ~7.5 MB · Signed & notarized |
| **Windows (x64)** | [`Winmino_*_x64-setup.exe`](https://github.com/getsolaris/winmino/releases/latest) / `.msi` | ~3.3–4.8 MB |

---

## Features

- **Live Multi-Monitor Window Ledge Detection** — Tracks open desktop windows across all connected displays in real time (with Z-order clipping, display hot-plug auto-resize, and Windows HiDPI + `DWMWA_CLOAKED` filtering) so dominoes and gadgets snap cleanly onto visible window top edges and the virtual screen floor.
- **3 Domino Types**
  - **Classic** — Balanced ivory dominoes for standard chain reactions.
  - **Heavy Steel** — High-density, high-momentum tiles that knock through heavy setups.
  - **Light** — Lightweight, bouncy tiles for fast cascades.
- **7 Physics Gadgets (Rube Goldberg)**
  - **Marble** — Rolls along window ledges and launches off edges in parabolic arcs.
  - **Ramp** — Bridges gaps between windows or accelerates marbles down inclines.
  - **Trampoline** — High-restitution spring pad that bounces falling items onto higher or adjacent windows.
  - **Seesaw** — Pivoting lever joint that launches objects on the opposite side on impact.
  - **Spinner** — Free-spinning 4-blade pinwheel that bats and deflects falling items.
  - **Portal** — Paired entry/exit portals that teleport marbles and dominoes across windows for infinite loops.
  - **Goal Bell** — Finish bell that rings with harmonic chimes, confetti, and a run summary (`fallen count` & `elapsed time`).
- **Auto-Fill, Trigger Webhook & Course Sharing**
  - **Auto-Fill** — One-click course generator that lays out dominoes, marbles, bridging ramps, and a Goal Bell across your open windows.
  - **Local Trigger Hook (`127.0.0.1:47821`)** — Trigger the cascade automatically when an AI agent or build finishes (`curl -s -X POST "http://127.0.0.1:47821/trigger?auto=1"`), with one-click `Copy curl` in the popover and CSRF origin protection.
  - **Course Copy / Paste JSON** — Export and share screen-normalized course blueprints via clipboard.
- **Physics, Audio & Window Controls**
  - Gravity & speed presets: **Earth (1G)**, **Moon (0.2G)**, **Slow Motion (0.35x)**, plus optional **Auto Slow-Mo** highlights on trampoline jumps, portal warps, and goal strikes.
  - Window motion reaction: **Attach** (items move with dragged windows) or **Inertia** (moving windows impart momentum).
  - **Musical Dominoes (`♪ Musical`)** — Toggle between realistic procedural clacks and an ascending C-major pentatonic marimba scale in Web Audio.
  - **Replay** — Instant snapshot restore to reset every domino and gadget back to its starting pose.
- **Native Menubar Experience**
  - Animated menubar tray icon reflecting idle, placement, and falling states, kept templated on macOS to match light/dark menu bars.
  - Compact native-style popover with macOS `NSVisualEffectView` vibrancy, live light/dark system appearance sync, JSON-based English (default) / Korean localization, persistent settings, and procedural Web Audio clack/musical sounds.

---

## Controls & Shortcuts

| Action | Default Input |
| --- | --- |
| Place domino / gadget | Hold `⌃⌥` (`Control + Option`) + Left-click / Drag |
| Push / knock over | Hold trigger key + Right-click Drag |
| Erase items | Hold `⇧` (`Shift`) while interactive (`⌥` when using `⌃⇧` trigger) |
| Flip direction (Marble / Ramp / Trampoline / Portal) | Press `R` (works even while unfocused) or scroll mouse wheel while interactive |
| Toggle persistent placement mode | `⌘⇧D` |
| Replay (restore snapshot) | `⌘⇧R` |
| Clear all items | `⌘⇧C` |

> The placement trigger hotkey can be customized in the menubar popover (`⌃⌥`, `⌥`, `⌃⇧`, `⌘⌥`, or `⌘⇧D` toggle-only) and is persisted automatically.

---

## How It Works

- **Live Multi-Monitor Ledge & Z-Order Clipping** (`src-tauri/src/window_tracker.rs`, `platform/`) — Unions active displays on macOS CoreGraphics / Windows Virtual Screen (with HiDPI scaling & `DWMWA_CLOAKED` filtering), auto-resizes the overlay on monitor hot-plug, offsets negative-origin displays seamlessly, and subtracts occluded spans from front windows.
- **60fps Rapier2D Physics World** (`src-tauri/src/physics.rs`) — Simulates rigid-body dominoes, rolling marbles, ramps, trampolines, revolute-joint seesaws & spinners, paired sensor portals, and goal bells in Rust, supporting Auto-Fill course generation, normalized JSON course import/export, Auto Slow-Mo highlights, and `Attach` / `Inertia` window motion transfer.
- **Loopback Trigger Webhook** (`src-tauri/src/webhook.rs`) — Lightweight `127.0.0.1` HTTP server (`POST /trigger`, `/auto`, `/replay`, `/clear`, `GET /status`, `/health`) with `Origin` header rejection for browser CSRF protection so shell commands and AI agent hooks can trigger cascades safely.
- **Click-Through Overlay Safety** (`src-tauri/src/lib.rs`, `src/overlay.ts`) — Runs as a transparent always-on-top overlay with cursor pass-through enabled by default, switching to interactive input only while holding your trigger hotkey or toggling placement mode.
- **Procedural Web Audio** (`src/audio.ts`) — Synthesizes realistic domino clacks, ascending pentatonic musical notes (`♪ Musical`), marble impacts, spring bounces, portal warps, and harmonic goal chimes in real time with zero bundled audio files.

---

## Build from Source

### Prerequisites

- [Node.js](https://nodejs.org/) & [pnpm](https://pnpm.io/)
- [Rust toolchain](https://www.rust-lang.org/tools/install) (Edition 2021)
- Platform prerequisites for [Tauri 2](https://v2.tauri.app/start/prerequisites/) (Xcode Command Line Tools on macOS)

### Development

```bash
# Install frontend dependencies
pnpm install

# Run the desktop app in development mode
pnpm tauri dev
```

### Build & Test

```bash
# Type-check & build frontend assets
pnpm build

# Run Rust physics & model unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build local unsigned desktop bundle (without updater signing key)
pnpm tauri:build:local

# Bump version, create release tag, and publish via GitHub Releases (see docs/RELEASE.md)
pnpm release 0.2.0
```

---

<details>
<summary><strong>Project Structure &amp; Navigation Map</strong> (for contributors)</summary>

### Project Structure

```text
winmino/
├── AGENTS.md               # Agent constitution & governance signposts
├── LICENSE                 # MIT license
├── README.md               # English documentation & navigation map
├── README.ko.md            # Korean documentation & navigation map
├── .github/workflows/      # GitHub Actions CI (ci.yml) & Release (release.yml)
├── index.html              # Transparent click-through overlay entry & HUD
├── popover.html            # Native-style menubar popover markup
├── assets/                 # App icon master, README banner, and multi-window demo (GIF/MP4)
├── scripts/
│   └── release.mjs         # SemVer version sync & git release tag helper
├── docs/
│   ├── STATUS.md           # Health baseline, blockers, milestones & delete-zone
│   ├── DECISIONS.md        # Durable architecture/design decisions & removals
│   └── RELEASE.md          # GitHub Releases & auto-updater setup guide
├── src/                    # Frontend overlay canvas, audio synth, popover UI
│   ├── overlay.ts          # 2D Canvas renderer, ghost/trajectory previews, input
│   ├── popover.ts          # Menubar popover controls & IPC bindings
│   ├── updater.ts          # In-app auto-update check, download progress, relaunch
│   ├── popover.css         # System light/dark native macOS popover styles
│   ├── i18n.ts             # JSON locale loader & DOM translation helpers
│   ├── theme.ts            # Live OS light/dark theme sync (Tauri + matchMedia)
│   ├── locales/            # Bundled UI translation JSON files (en.json, ko.json)
│   ├── audio.ts            # Procedural Web Audio impact & placement sounds
│   └── types.ts            # Shared TypeScript IPC & placeable specs
└── src-tauri/              # Rust backend & Tauri v2 host
    ├── tauri.conf.json     # Overlay & popover window config
    ├── icons/              # macOS (.icns), Windows (.ico), PNG app icons
    └── src/
        ├── lib.rs          # Tauri commands, global shortcuts, 60fps loop
        ├── models.rs       # Shared serde types, hotkeys, PlaceableKind specs
        ├── physics.rs      # Rapier2D world, gadgets, Auto-Fill, course JSON, replay
        ├── webhook.rs      # Loopback HTTP trigger server (127.0.0.1) for CLI/agent hooks
        ├── window_tracker.rs # Z-order ledge clipping & velocity tracking
        ├── tray.rs         # Animated menubar tray icon & popover anchor
        ├── settings.rs     # Persistent JSON settings store
        └── platform/       # macOS (CoreGraphics) & Windows (DWM) providers
```

### Navigation & Verification Map

| Need | Canonical Location | Verify With |
| --- | --- | --- |
| Modify physics, gadgets, Auto-Fill, or course JSON | `src-tauri/src/physics.rs`, `src-tauri/src/models.rs` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Modify local HTTP trigger webhook | `src-tauri/src/webhook.rs`, `src-tauri/src/lib.rs` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Change trigger hotkeys or settings persistence | `src-tauri/src/models.rs`, `src-tauri/src/settings.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/platform/` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Adjust window ledge detection / Z-order clipping | `src-tauri/src/window_tracker.rs`, `src-tauri/src/platform/` | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Update overlay rendering, HUD, or trajectory preview | `src/overlay.ts`, `index.html`, `src/types.ts` | `npx tsc --noEmit && pnpm build` |
| Update procedural Web Audio sounds | `src/audio.ts` | `npx tsc --noEmit && pnpm build` |
| Update menubar popover UI, i18n, theme sync, or tray icon | `popover.html`, `src/popover.css`, `src/popover.ts`, `src/i18n.ts`, `src/theme.ts`, `src/locales/`, `src-tauri/src/tray.rs`, `src-tauri/tauri.conf.json` | `npx tsc --noEmit && pnpm build` |
| Configure releases, GitHub Actions, or in-app auto-updater | `.github/workflows/release.yml`, `.github/workflows/ci.yml`, `scripts/release.mjs`, `src/updater.ts`, `docs/RELEASE.md`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json` | `pnpm release 0.2.0 --dry-run` & `cargo test --manifest-path src-tauri/Cargo.toml` |
| Check current health, blockers, or delete-zone | `docs/STATUS.md` | Compare claims against `cargo test`, `clippy`, `pnpm build` |
| Review past design decisions & removals | `docs/DECISIONS.md` | Cross-check referenced source files |

</details>

---

## License

Winmino is released under the [MIT License](./LICENSE).
