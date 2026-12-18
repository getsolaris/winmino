#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const SEMVER_RE = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, "..");

const pkgPath = path.join(rootDir, "package.json");
const tauriConfPath = path.join(rootDir, "src-tauri", "tauri.conf.json");
const cargoTomlPath = path.join(rootDir, "src-tauri", "Cargo.toml");
const cargoLockPath = path.join(rootDir, "src-tauri", "Cargo.lock");

function printUsage() {
  console.error("Usage: pnpm release <version> [--dry-run] [--no-git]");
  console.error("Example: pnpm release 0.2.0");
}

function run(cmd, args, options = {}) {
  return execFileSync(cmd, args, {
    cwd: rootDir,
    encoding: "utf8",
    stdio: options.capture ? ["ignore", "pipe", "pipe"] : "inherit",
  });
}

function updateCargoPackageVersion(tomlText, nextVersion) {
  const packageSectionRe = /(\[package\][\s\S]*?^version\s*=\s*")([^"]+)(")/m;
  if (!packageSectionRe.test(tomlText)) {
    throw new Error("Could not locate [package] version in src-tauri/Cargo.toml");
  }
  return tomlText.replace(packageSectionRe, `$1${nextVersion}$3`);
}

function main() {
  const rawArgs = process.argv.slice(2);
  const flags = new Set(rawArgs.filter((arg) => arg.startsWith("--")));
  const positional = rawArgs.filter((arg) => !arg.startsWith("--"));

  if (positional.length !== 1 || flags.has("--help") || flags.has("-h")) {
    printUsage();
    process.exit(1);
  }

  const dryRun = flags.has("--dry-run");
  const noGit = flags.has("--no-git");
  const version = positional[0].replace(/^v/, "");

  if (!SEMVER_RE.test(version)) {
    console.error(`Invalid semantic version: "${positional[0]}"`);
    console.error("Expected format like 0.2.0 or 0.2.0-beta.1");
    process.exit(1);
  }

  const tag = `v${version}`;

  const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
  const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, "utf8"));
  const cargoToml = fs.readFileSync(cargoTomlPath, "utf8");

  const prevVersion = pkg.version;
  pkg.version = version;
  tauriConf.version = version;
  const nextCargoToml = updateCargoPackageVersion(cargoToml, version);

  const pubkey = tauriConf?.plugins?.updater?.pubkey ?? "";
  if (typeof pubkey !== "string" || pubkey.trim().length === 0) {
    console.warn(
      "[warn] plugins.updater.pubkey in src-tauri/tauri.conf.json is empty."
    );
    console.warn(
      "       Generate a Tauri updater keypair before pushing a release tag (see docs/RELEASE.md)."
    );
  }

  console.log(`Version bump: ${prevVersion} -> ${version} (tag: ${tag})`);
  console.log("Files to update:");
  console.log("  - package.json");
  console.log("  - src-tauri/tauri.conf.json");
  console.log("  - src-tauri/Cargo.toml");

  if (dryRun) {
    console.log("[dry-run] No files modified and no git commands executed.");
    return;
  }

  let isGitRepo = false;
  if (!noGit) {
    try {
      run("git", ["rev-parse", "--is-inside-work-tree"], { capture: true });
      isGitRepo = true;
    } catch {
      console.warn(
        "[warn] Not inside a git repository; skipping commit and tag creation."
      );
    }
  }

  if (isGitRepo) {
    const dirty = run("git", ["status", "--porcelain"], { capture: true }).trim();
    if (dirty.length > 0) {
      console.error(
        "Working tree has uncommitted changes. Commit or stash them before running pnpm release."
      );
      process.exit(1);
    }

    const existingTag = run("git", ["tag", "-l", tag], { capture: true }).trim();
    if (existingTag === tag) {
      console.error(`Git tag "${tag}" already exists.`);
      process.exit(1);
    }
  }

  fs.writeFileSync(pkgPath, `${JSON.stringify(pkg, null, 2)}\n`, "utf8");
  fs.writeFileSync(
    tauriConfPath,
    `${JSON.stringify(tauriConf, null, 2)}\n`,
    "utf8"
  );
  fs.writeFileSync(cargoTomlPath, nextCargoToml, "utf8");

  const stagedFiles = [
    "package.json",
    "src-tauri/tauri.conf.json",
    "src-tauri/Cargo.toml",
  ];

  if (fs.existsSync(cargoLockPath)) {
    try {
      run("cargo", [
        "update",
        "--manifest-path",
        cargoTomlPath,
        "--workspace",
        "--offline",
      ]);
      stagedFiles.push("src-tauri/Cargo.lock");
    } catch {
      console.warn(
        "[warn] Could not refresh src-tauri/Cargo.lock automatically; run cargo test to sync it."
      );
    }
  }

  if (isGitRepo) {
    run("git", ["add", ...stagedFiles]);
    run("git", ["commit", "-m", `chore(release): ${tag}`]);
    run("git", ["tag", "-a", tag, "-m", `Release ${tag}`]);

    console.log("");
    console.log(`Created release commit and tag ${tag}.`);
    console.log("Push to GitHub to trigger macOS + Windows release builds:");
    console.log("  git push origin main --follow-tags");
  } else {
    console.log("");
    console.log(`Updated version files to ${version}.`);
  }
}

main();
