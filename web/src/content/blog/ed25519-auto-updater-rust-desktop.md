---
title: "Signed auto-updates in Rust desktop apps with Ed25519 verification"
description: "How gpui-starter checks a JSON release manifest, verifies Ed25519 signatures over staged binary digests before swapping executables, and avoids common desktop updater pitfalls."
date: 2026-12-22
tags: [Rust, GPUI, auto-updater, security, distribution]
draft: false
---

The updater in [gpui-starter](https://github.com/freeoxide/gpui-starter) (`src/services/updater/mod.rs`) checks a JSON release manifest for newer versions, notifies the user, and verifies a staged binary before swapping it in at startup. It never downloads binaries itself.

## Opt-in Cargo feature

Apps that ship through a store or package manager do not need HTTP, crypto, or notification crates compiled in. The updater sits behind the `updater` Cargo feature, which `standard` builds leave out and `full` builds turn on. Turning on `updater` also enables the [notifications](/docs/notifications/) subsystem so update events land in the in-app inbox and go to the OS when the user allows it.

The app only fetches a small JSON manifest and runs a semver check against `CARGO_PKG_VERSION`. Something outside the updater stages the file and writes the swap marker, whether that is your own download manager, a sidecar helper, or an external installer. On the next launch, the app checks the staged file's Ed25519 signature before replacing itself.

## Updater state

All state lives in the `UpdateSnapshot` GPUI global, read through `updater::snapshot(cx)`. Its `status` field uses a five-state enum in `src/services/updater/types.rs`:

```rust
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, notes: String },
    Error(String),
}
```

`UpdateSnapshot` also stores `current_version`, `last_check`, `update_channel`, `check_retry_count`, and `cached_manifest`. The `update_channel` config key defaults to `"stable"` and accepts `"beta"` or `"nightly"`, though changing it does nothing to the manifest URL or version check right now.

Checks run inside the private `check` module (`src/services/updater/check.rs`). There is no public API to trigger a manual check from outside `src/services/updater/`. Duplicate calls while status is `Checking` return early, and wasm targets report `UpToDate` without touching the network.

## Scheduling, connectivity, and backoff

Call `gpui_starter::updater::initialize(cx)` after installing the Tokio runtime. It initializes `UpdateSnapshot` and spawns two background tasks if `auto_checks_enabled` returns `true`, which requires `update_check_on_startup` set to `true` (default `false`) and a compiled-in manifest URL other than the placeholder `https://releases.example.com/manifest.json`.

| Constant | Value | Role |
|---|---|---|
| `STARTUP_CHECK_DELAY_SECS` | 5 | Delay before the first check after launch |
| `PERIODIC_CHECK_INTERVAL_SECS` | 14400 (4h) | Interval between periodic checks |
| `MAX_UPDATE_RETRIES` | 3 | Maximum retry attempts per failed check |
| `RETRY_BASE_DELAY_SECS` | 30 | Base delay for exponential backoff |

The periodic loop fires only when status is `Idle`, `UpToDate`, or `Error`. Before making a network call, `check_for_updates` checks `crate::connectivity::snapshot(cx)`. Offline apps skip the request and jump straight to the failure path.

Failures set `UpdateStatus::Error` and retry with exponential backoff: 30s, 60s, and 120s (`RETRY_BASE_DELAY_SECS * 2^(new_count - 1)`). When the third retry fails, the updater sends an error notification and waits for the next 4-hour tick. A passing check resets `check_retry_count` to 0 and caches the manifest until `PERIODIC_CHECK_INTERVAL_SECS` passes.

`UpdateManifest` parses `version`, `release_notes`, and `platforms`, though the check path only reads `version` and `release_notes`. Per-platform URLs, sizes, and signatures are parsed and ignored.

## Staged swaps with `pending-swap.json`

At startup, `check_pending_swap` looks for `updates/pending-swap.json` in the app data folder.

| Field | Value |
|---|---|
| `source_path` | Path to the staged single-file executable |
| `version` | Target semver string |
| `signature` | Base64-encoded 64-byte Ed25519 signature over the file's SHA-256 digest |

`run_pending_swap` in `src/services/updater/apply.rs` walks through the marker in order:

| Condition | Marker | Outcome |
|---|---|---|
| Unparseable JSON or missing `source_path` | Deleted | Nothing swapped |
| `version` not strictly newer than running version | Deleted | Nothing changes |
| Empty or invalid `signature` | Deleted | Nothing swapped, status becomes `Error` |
| Signature valid | Used | `swap_installed_app` replaces the running binary |
| Filesystem swap fails | Kept | Inspect the error or retry |

## Ed25519 verification and the zero-key bug

The updater compiles a raw 32-byte public key into the binary with `include_bytes!("../updater_public_key.bin")` from `src/services/updater_public_key.bin`. Inside `verify_ed25519_signature`, it decodes the base64 signature, verifies it is 64 bytes long, streams `source_path` in 64 KiB chunks into `sha2::Sha256`, and calls `ed25519_dalek::VerifyingKey::verify_strict(&hash, &signature)`.

`CHANGELOG.md` records why it uses `verify_strict`. With the committed all-zero placeholder public key, non-strict verification accepted forged signatures. Strict verification rejects weak and forged keys and signatures. You still have to replace `src/services/updater_public_key.bin` with a real generated key before shipping a build with the updater turned on.

## Caveats before shipping

`apply.rs` includes a `swap_bundle` helper for macOS `.app` bundles that moves the old app to `.app.old` and rolls back if moving the new one fails. Verification runs before that, and `verify_ed25519_signature` calls `std::fs::File::open` on `source_path`. Because a `.app` bundle is a directory, opening it fails and the swap gets rejected. Updating macOS bundles means verifying an archive or single-file payload before unpacking it.

`DEFAULT_MANIFEST_URL` reads `option_env!("GPUI_UPDATE_MANIFEST_URL")` at compile time. Leaving it unset falls back to `https://releases.example.com/manifest.json` and turns off automatic checks. Packaging scripts enforce that variable explicitly:

| Script | `GPUI_UPDATE_MANIFEST_URL` |
|---|---|
| `build-deb.sh` | Must be unset (uses OS package manager) |
| `build-rpm.sh` | Must be unset (uses OS package manager) |
| `build-flatpak.sh` | Must be unset (uses OS package manager) |
| `build-appimage.sh` | Must be set |
| `build-windows-portable.sh` | Must be set |

The default packaging scripts and `.github/workflows/release.yml` also build with default features, so they leave `updater` out unless you pass `--features updater`.

Reference and key-generation steps live in the [auto-updater docs](/docs/auto-updater/). Related posts cover [Rust desktop app distribution](/blog/rust-desktop-app-distribution/), the [Rust desktop security guide](/blog/rust-desktop-security-guide/), and [CI/CD for Rust desktop apps](/blog/rust-desktop-ci-cd-guide/).
