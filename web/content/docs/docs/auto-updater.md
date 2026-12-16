---
title: Auto-Updater
description: Signed auto-updates with Ed25519 verification, GitHub Releases integration, and user prompts.
---

The auto-updater service (`src/services/updater/mod.rs`) checks for new versions by fetching the signed update manifest and comparing its version with the current app version (semver). When a newer version is available it sets the status to `Available` and dispatches a notification. Nothing in the check path downloads an artifact or runs codesign verification. It runs on a 4-hour periodic timer.

This page covers the update lifecycle, manifest format, signature verification, configuration, and the release pipeline. For the notification system that delivers update prompts, see [Notifications](/docs/notifications/). For the CI workflow, see [CI/CD for Rust desktop apps](/blog/rust-desktop-ci-cd-guide/).

## Update lifecycle

The updater follows a state machine with five states:

```
Idle -> Checking -> UpToDate
                 |       -> Available { version, notes }
                 |       -> Error (on failure)
```

Each state is represented by `UpdateStatus`:

```rust
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, notes: String },
    Error(String),
}
```

The current state is stored as a GPUI global (`UpdateSnapshot`). Any component can read it with `snapshot(cx)`. The status bar in `src/shell/status_bar.rs` uses this to display update indicators.

### When checks happen

The updater checks on three triggers:

1. **Startup**: 5 seconds after `initialize(cx)` is called during app init.
2. **Periodic**: Every 4 hours, but only if the current status is `Idle`, `UpToDate`, or `Error`. Checks are skipped while a check is already in progress.
3. **Manual**: Call `check_for_updates` from app/services code (for example a menu item handler).

Before each check, the updater verifies network connectivity. If the app is offline, the check fails immediately and retry backoff kicks in.

## Initialization

Call `initialize` during app startup, after the Tokio runtime global is installed:

```rust
services::updater::initialize(cx);
```

This installs the `UpdateSnapshot` global and schedules both the startup and periodic check loops.

## Checking for updates

Automatic checks (startup and periodic) run only when the `update_check_on_startup` config is enabled (default false) and a non-placeholder manifest URL is configured (`auto_checks_enabled` in `src/services/updater/mod.rs`). The manual call below always runs.

You can trigger a check programmatically:

```rust
// Crate-internal check entry point (src/services/updater/check.rs):
pub fn check_for_updates(cx: &mut App) { /* ... */ }
```

The check is guarded: if the status is already `Checking`, the call is a no-op. On wasm the check resolves to `UpToDate` without fetching a manifest. On a successful check, the manifest version is compared against the current app version using semver. If newer, the status moves to `Available` and a notification is dispatched.

## Applying an update

The starter does not download update artifacts and does not write the pending-swap marker itself. If your release pipeline placed a signed marker (naming a staged source file), `check_pending_swap` consumes it at startup: it re-verifies the marker's Ed25519 signature over the SHA-256 of the staged source file against the bundled public key, refuses the swap when the signature is missing or invalid, and otherwise swaps the binary (replacing the whole `.app` bundle on macOS when the source is a bundle) on a background executor.

## Manifest format

The updater fetches a JSON manifest from a configurable URL:

```json
{
  "version": "0.3.0",
  "release_notes": "Fixed crash on startup, added dark theme variants.",
  "platforms": {
    "macos-aarch64": {
      "url": "https://github.com/myorg/gpui-app/releases/download/v0.3.0/GPUI-Starter-0.3.0.dmg",
      "signature": "base64-encoded-ed25519-signature",
      "size": 84926864
    },
    "linux-x86_64": {
      "url": "https://example.com/app-linux.tar.gz",
      "signature": "",
      "size": 42318848
    }
  }
}
```

Platform keys use the pattern `{os}-{arch}`: `macos-aarch64`, `linux-x86_64`, `windows-x86_64`. The `release_notes`, `platforms`, and `signature` fields default to empty if omitted. An empty signature refuses the swap: the marker is deleted and no unverified binary is installed.

## Configuration

### Manifest URL

Set the manifest URL at compile time via the `GPUI_UPDATE_MANIFEST_URL` environment variable:

```bash
GPUI_UPDATE_MANIFEST_URL=https://releases.myapp.com/manifest.json cargo build --release
```

If not set, it defaults to `https://releases.example.com/manifest.json`. Set this env var in your build pipeline to point to your actual manifest.

### Update channels

Channels are stored in the persisted app config and read at startup:

```rust
let snap = updater::snapshot(cx);
println!("Channel: {}", snap.update_channel);
```

The default channel is `"stable"`. The channel value is persisted in the config file and survives restarts. There is no runtime channel setter, and `fetch_manifest` only GETs the configured URL — the channel reaches the server only if your deployment encodes it in that URL.

### Retry and backoff

Failed checks retry with exponential backoff. After repeated failures, the status moves to `Error` and a notification is dispatched. Successful checks reset the retry counter.

### Timing constants

| Constant | Value | Purpose |
|----------|-------|---------|
| `STARTUP_CHECK_DELAY_SECS` | 5 | Delay before first check after launch |
| `PERIODIC_CHECK_INTERVAL_SECS` | 14400 (4h) | Time between automatic checks |
| `MAX_UPDATE_RETRIES` | 3 | Max retry attempts for a check |
| `RETRY_BASE_DELAY_SECS` | 30 | Base delay for exponential backoff |

## Ed25519 signing

The swap path verifies that staged source files were signed by you and not tampered with. The pending-swap marker carries a base64 Ed25519 signature; before swapping, the updater computes the SHA-256 hash of the staged source file and verifies the signature against that hash using the embedded public key (`src/services/updater_public_key.bin`, a raw 32-byte file compiled in via `include_bytes!`). Nothing downloads assets in the check path.

### Generating keys

Generate a key pair with Python's `cryptography` package:

```bash
python3 -c "
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
key = Ed25519PrivateKey.generate()
pub = key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
open('updater_public_key.bin', 'wb').write(pub)
import base64; print(base64.b64encode(key.private_bytes_raw()).decode())
"
```

Place `updater_public_key.bin` at `src/services/updater_public_key.bin`. Store the printed base64 private key as the `UPDATE_SIGNING_KEY` GitHub secret.

## Release pipeline

The `.github/workflows/release.yml` workflow handles the full release cycle across macOS, Linux, and Windows:

1. **Build**: Compiles release binaries per platform, packages installers/bundles (`.app` + DMG on macOS with codesigning, deb/rpm/AppImage/flatpak on Linux, portable zip + Inno Setup on Windows), and uploads all assets to the GitHub Release.
2. **Sign**: `scripts/generate-manifest.sh` computes asset SHA-256 hashes, signs the manifest with `UPDATE_SIGNING_KEY`, and produces `manifest.json`.
3. **Deploy**: Pushes `manifest.json` to the `gh-pages` branch.

Trigger a release by pushing a tag (`git tag v0.3.0 && git push origin v0.3.0`) or using the workflow dispatch.

## Reading state in the UI

The `UpdateSnapshot` global holds the current update state:

```rust
let snap = updater::snapshot(cx);
match &snap.status {
    UpdateStatus::Available { version, notes } => {
        // Show "Update available: v{version}" with notes
    }
    UpdateStatus::Error(err) => { /* show error */ }
    _ => {}
}
```

The status bar (`src/shell/status_bar.rs`) renders these states. You can use it as a reference.

## Related docs

- [Notifications](/docs/notifications/) - How update prompts are delivered to the user
- [Getting Started](/docs/getting-started/) - Project setup and structure overview
- [Architecture](/docs/architecture/) - How services, globals, and actions fit together
- [CI/CD for Rust desktop apps](/blog/rust-desktop-ci-cd-guide/) - Full guide to the release workflow
- [Rust desktop app distribution](/blog/rust-desktop-app-distribution/) - Packaging, signing, and notarization
- [Rust desktop security guide](/blog/rust-desktop-security-guide/) - Signing, verification, and secure delivery
