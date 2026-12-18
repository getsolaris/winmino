# Winmino Release & Auto-Update Guide

Winmino ships macOS (Apple Silicon + Intel) and Windows (x64) builds via **GitHub Releases** and delivers signed in-app updates through `tauri-plugin-updater` (`latest.json`).

---

## 1. One-Time Setup

### 1.1 Connect Git & Push to GitHub

```bash
git init -b main
git remote add origin https://github.com/getsolaris/winmino.git
git add .
git commit -m "chore: initial Winmino repository"
git push -u origin main
```

### 1.2 Generate Tauri Updater Signing Keypair (Required for Auto-Update)

Tauri v2 requires an Ed25519 (minisign) signature for all auto-update packages. This keypair is free and separate from an Apple Developer certificate.

```bash
pnpm tauri signer generate -w ~/.tauri/winmino.key
```

1. **Public key** (`~/.tauri/winmino.key.pub`): copy the full string into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` and commit it.
2. **Private key** (`~/.tauri/winmino.key`): **never commit this file.** Add it as a GitHub repository secret:
   - Go to **GitHub → Settings → Secrets and variables → Actions → New repository secret**
   - `TAURI_SIGNING_PRIVATE_KEY`: full contents of `~/.tauri/winmino.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: the password you chose (leave blank or omit if empty)

Or via GitHub CLI:

```bash
gh secret set TAURI_SIGNING_PRIVATE_KEY -R getsolaris/winmino < ~/.tauri/winmino.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD -R getsolaris/winmino
```

### 1.3 Optional: macOS Code Signing & Notarization

Without an Apple Developer account, macOS `.dmg` builds still succeed and auto-updates still work, though first-time users must clear Gatekeeper quarantine (`xattr -cr /Applications/Winmino.app`).

To enable notarized macOS builds later, add `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, and `APPLE_TEAM_ID` to GitHub Actions Secrets and uncomment the corresponding `env:` lines in `.github/workflows/release.yml`.

---

## 2. Cutting a Release

1. Ensure `main` is clean and all local verification passes:
   ```bash
   cargo fmt --manifest-path src-tauri/Cargo.toml --check
   cargo test --manifest-path src-tauri/Cargo.toml
   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
   npx tsc --noEmit && pnpm build
   ```
2. Bump versions across `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and create the release commit + tag:
   ```bash
   pnpm release 0.2.0
   ```
   *(Use `pnpm release 0.2.0 --dry-run` first if you want to preview without modifying files.)*
3. Push the commit and tag to trigger `.github/workflows/release.yml`:
   ```bash
   git push origin main --follow-tags
   ```
4. Wait for the **Release** workflow to finish all three targets (macOS Apple Silicon, macOS Intel, Windows x64). `tauri-action` creates a **Draft** release with installers, `.sig` files, and the merged `latest.json`.
5. Open **GitHub → Releases**, review the draft release notes, and click **Publish release**.
   > In-app auto-updates query `https://github.com/getsolaris/winmino/releases/latest/download/latest.json`, which becomes live as soon as the draft release is published.

---

## 3. Local Unsigned Build

Because `bundle.createUpdaterArtifacts` is `true` for CI releases, running a plain `pnpm tauri build` locally expects `TAURI_SIGNING_PRIVATE_KEY`. For quick local packaging without signing keys, run:

```bash
pnpm tauri:build:local
```
