---
title: "Rust desktop auto-updater: update checks for GPUI"
label: Auto-updater
description: "What the gpui-starter updater does: check a JSON manifest, notify the user, and apply a staged, Ed25519-signed binary. It does not download updates."
---

The updater (`src/services/updater/mod.rs`) does two things. It checks a JSON manifest for a newer version and notifies the user, and at startup it installs a signed binary that something else has already staged. It does not download updates.

It is a starting point, not a finished update system. Before you ship it:

- **Enable the feature.** Build with `--features updater`. The default `standard` set does not include it. `full` does.
- **Add the feature to the packaging builds.** The scripts and `.github/workflows/release.yml` build with default features, so the packages they produce have no updater, even where `GPUI_UPDATE_MANIFEST_URL` is set.
- **Replace the public key.** The committed `src/services/updater_public_key.bin` is a placeholder of 32 zero bytes and gives no protection. See [Generating keys](#generating-keys).
- **Turn on automatic checks.** They are off by default.
- **Write the download step.** Fetch the artifact, stage it, and write the [swap marker](#applying-an-update).

## Update lifecycle

The status is one of five states:

```flow
`Idle`

`Checking`
  `UpToDate`
  `Available { version, notes }`
  `Error`  # on failure
```

```rust
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, notes: String },
    Error(String),
}
```

The current state is stored in the `UpdateSnapshot` GPUI global. Read it with `updater::snapshot(cx)`. The status bar in `src/shell/status_bar.rs` shows it.

### When checks happen

Automatic checks run on two triggers. Both require the `update_check_on_startup` config key to be `true` (default `false`) and a manifest URL other than the placeholder (`auto_checks_enabled` in `src/services/updater/mod.rs`).

1. **Startup**: 5 seconds after `initialize(cx)`.
2. **Periodic**: every 4 hours, only while the status is `Idle`, `UpToDate`, or `Error`.

Before each check, the updater checks connectivity. If the app is offline, the check fails at once and enters the retry path.

## Initialization

Call `initialize` during app startup, after the Tokio runtime is installed:

```rust
gpui_starter::updater::initialize(cx);
```

It installs the `UpdateSnapshot` global and starts the check loops. The function exists only with the `updater` Cargo feature, which also enables `notifications`.

## Checking for updates

There is no public entry point for a manual check. `check_for_updates` is in the private `check` module, so code outside `src/services/updater/` cannot call it.

If the status is already `Checking`, the call does nothing. On wasm, the check reports `UpToDate` without fetching a manifest. On success, the manifest version is compared with the running version. If the manifest version is newer, the status becomes `Available` and a notification is recorded. The notification reaches the OS only when the user has notifications enabled.

## Applying an update

The starter does not download update artifacts and does not write the swap marker. Your own download code or installer must write `pending-swap.json` into the `updates` folder under the app data directory. The marker has three fields:

- `source_path`: the staged executable, as a single file.
- `version`: must be newer than the running version.
- `signature`: base64 Ed25519 signature over the SHA-256 digest of the staged file.

`check_pending_swap` runs at startup and handles the marker as follows:

- If `version` is not newer, the marker is deleted and nothing changes.
- If `signature` is empty or fails verification, the marker is deleted, nothing is installed, and the status becomes `Error`.
- Otherwise the running executable is replaced. If the replacement fails, the marker is kept and the status becomes `Error`.

A macOS `.app` bundle does not work as a source. The code has a bundle swap, but signature verification runs first and reads `source_path` as a file. A bundle is a directory, so the read fails and the update is refused.

## Manifest format

The updater fetches a JSON manifest from the URL set at compile time (see [Manifest URL](#manifest-url)). This example uses made-up values:

```json
{
  "version": "1.2.0",
  "release_notes": "Fixed crash on startup.",
  "platforms": {
    "macos-aarch64": {
      "url": "https://github.com/<owner>/<repo>/releases/download/v1.2.0/GPUI-Starter-1.2.0.dmg",
      "signature": "base64-encoded-ed25519-signature",
      "size": 84926864
    },
    "windows-x86_64": {
      "url": "https://github.com/<owner>/<repo>/releases/download/v1.2.0/GPUI-Starter-1.2.0-x86_64-windows.exe",
      "signature": "base64-encoded-ed25519-signature",
      "size": 42318848
    }
  }
}
```

Only `version` and `release_notes` affect the check. The updater parses `platforms`, but no code reads the per-platform `url`, `signature`, or `size`. Signatures in the manifest are not verified in the app. Only the swap marker's signature is checked (see [Applying an update](#applying-an-update)). `release_notes` and `platforms` default to empty when omitted.

The generated manifest uses these keys: `macos-aarch64` and `macos-x86_64` (both point at the universal DMG), and `windows-x86_64` (the bare exe). It has no Linux entry.

## Configuration

### Manifest URL

The URL is read at compile time from the `GPUI_UPDATE_MANIFEST_URL` environment variable:

```bash
GPUI_UPDATE_MANIFEST_URL=https://releases.myapp.com/manifest.json cargo build --release --features updater
```

If unset, the URL is the placeholder `https://releases.example.com/manifest.json`, and automatic checks stay off. The release workflow sets it to `https://<owner>.github.io/<repo>/manifest.json`.

Some build scripts need the variable unset and others need it set. `build-deb.sh`, `build-rpm.sh`, and `build-flatpak.sh` fail if it is set. `build-appimage.sh` and `build-windows-portable.sh` fail if it is unset.

### Update channels

The `update_channel` config key (default `"stable"`) is read at startup and stored in `UpdateSnapshot.update_channel`. Known values are `stable`, `beta`, and `nightly`. Other values raise a config lint. An empty value falls back to `stable`. The channel does not change the manifest URL or the version check. There is no runtime setter.

### Retry and backoff

A failed check sets the status to `Error` and retries after 30 s, then 60 s, then 120 s. After the third retry fails, the updater sends an "Update check failed" notification and stops retrying. The periodic timer still runs checks from `Error`. A successful check resets the retry counter.

### Timing constants

| Constant | Value | Purpose |
|----------|-------|---------|
| `STARTUP_CHECK_DELAY_SECS` | 5 | Delay before first check after launch |
| `PERIODIC_CHECK_INTERVAL_SECS` | 14400 (4h) | Time between automatic checks |
| `MAX_UPDATE_RETRIES` | 3 | Max retry attempts for a check |
| `RETRY_BASE_DELAY_SECS` | 30 | Base delay for exponential backoff |

## Ed25519 signing

The marker signature is checked against the raw 32-byte public key in `src/services/updater_public_key.bin`, compiled in with `include_bytes!`. The committed file is an all-zero placeholder. Signatures can be forged against that key, so replace it before you ship the updater.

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

`.github/workflows/release.yml` runs on a `v*` tag or on manual dispatch with a version input. The tag must match the `version` in `Cargo.toml`, or the publish job fails.

1. **Build**: `build-macos` builds a universal binary and packages DMGs. It codesigns and notarizes the `.app` when the Apple secrets are configured, and signs it ad hoc otherwise. `build-linux` produces tarballs, deb, rpm, and AppImage packages for each architecture. `build-windows` produces the bare exe, a zip, and an Inno Setup installer. `build-flatpak` produces the Flatpak bundle. Each job uploads its artifacts. No release has been published from this full set yet: the latest published release, v0.2.0, has one Apple Silicon DMG.
2. **Publish**: `publish-release` runs after all build jobs and the CI check. It writes `SHA256SUMS.txt`, creates the GitHub Release with every asset, then runs `scripts/generate-manifest.sh`.
3. **Sign**: `generate-manifest.sh` takes the SHA-256 digest of the DMG and the Windows exe, signs each digest with `UPDATE_SIGNING_KEY`, and writes `manifest.json`. Without the secret, this step fails after the GitHub Release is already created.
4. **Deploy**: pushes `manifest.json` to the `gh-pages` branch. GitHub Pages must serve that branch, or the manifest URL does not resolve.

## Reading state in the UI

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

## Related docs

- [Notifications](/docs/notifications/): how update prompts are delivered to the user
- [Getting Started](/docs/getting-started/): project setup and structure overview
- [Architecture](/docs/architecture/): how services, globals, and actions fit together
- [CI/CD for Rust desktop apps](/blog/rust-desktop-ci-cd-guide/): the release workflow
- [Rust desktop app distribution](/blog/rust-desktop-app-distribution/): packaging, signing, and notarization
- [Rust desktop security guide](/blog/rust-desktop-security-guide/): signing, verification, and secure delivery
