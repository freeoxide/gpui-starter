---
title: "Store secrets in the OS keyring from Rust and GPUI"
label: Secure storage
description: "Store tokens in the macOS Keychain, Windows Credential Manager or Linux keyutils from a GPUI app, and see which of them survive a reboot."
---

The `secure_storage` module (`src/services/secure_storage.rs`) keeps secret values in the operating system credential store. It wraps the [keyring](https://crates.io/crates/keyring) crate (v3.6.3) and exposes five functions: `initialize`, `snapshot`, `set_secret`, `get_secret`, and `delete_secret`. Secret values stay out of SQLite and log output.

The module compiles only with the `auth-core` feature. The `standard` default enables it. Builds with `--no-default-features` leave it out. On Linux, stored secrets are lost at reboot (see [Platform credential stores](#platform-credential-stores)).

## Platform credential stores

| Platform | Backend |
|----------|---------|
| macOS | Keychain Services (`apple-native`) |
| Linux | Kernel keyutils (`linux-native`) |
| Windows | Credential Manager (`windows-native`) |

The backend is chosen at compile time from the features on the `keyring` dependency in `Cargo.toml`. Keep all three features. A platform without its store feature falls back to keyring's in-memory mock, where writes are discarded and reads find nothing.

The Linux backend keeps secrets in kernel memory and needs no Secret Service daemon. A reboot clears them, so users have to sign in again. Secrets can survive a logout: keyring also links them to the user's [persistent keyring](https://man7.org/linux/man-pages/man7/persistent-keyring.7.html), which expires after the time in `/proc/sys/kernel/keys/persistent_keyring_expiry` unless it is accessed again. The [keyring keyutils docs](https://docs.rs/keyring/3.6.3/keyring/keyutils/index.html) describe this behavior.

To keep secrets across reboots on Linux, switch the `keyring` dependency to one of its Secret Service features, such as `sync-secret-service` or `linux-native-sync-persistent`. The starter does not enable either.

## Availability check and degraded mode

On startup, `src/app/init.rs` calls `secure_storage::initialize(cx)`. It builds a keyring entry for `gpui-starter` / `availability-check`. The probe never reads or writes a credential, so it does not prove the keyring grants access.

If the probe fails, the snapshot records the error and the `secure_storage` capability is marked `degraded` with `enabled` set to false.

Read the current state at any time:

```rust
let snap = secure_storage::snapshot(cx);
if !snap.available {
    // keyring is unreachable, show degraded UI
}
```

Capability rows appear on the [diagnostics](/docs/diagnostics/) page.

## API reference

`initialize`, `set_secret`, `get_secret`, and `delete_secret` take `&mut App`. `snapshot` takes `&App`. On wasm, `initialize` reports the store as unavailable, and every read, write and delete returns an error.

### `initialize`

```rust
pub fn initialize(cx: &mut App)
```

Call once during startup. Probes the keyring, sets the global `SecureStorageSnapshot`, and registers the capability. Returns nothing.

### `snapshot`

```rust
pub fn snapshot(cx: &App) -> SecureStorageSnapshot
```

Returns a clone of the current state. If `initialize` has not run, returns a default snapshot with `available` set to false.

### `set_secret`

```rust
pub fn set_secret(
    service: &str,
    key: &str,
    value: &str,
    cx: &mut App,
) -> Result<(), SecureStorageError>
```

Writes the value. On success, clears `last_error`. On failure, stores the error text in `last_error` and returns the error.

### `get_secret`

```rust
pub fn get_secret(
    service: &str,
    key: &str,
    cx: &mut App,
) -> Result<Option<SharedString>, SecureStorageError>
```

Returns `Ok(Some(value))` if the entry exists, `Ok(None)` if it does not, and `Err` if the read fails. Clears `last_error` on success. A failed read leaves `last_error` unchanged.

### `delete_secret`

```rust
pub fn delete_secret(
    service: &str,
    key: &str,
    cx: &mut App,
) -> Result<(), SecureStorageError>
```

Returns `Ok(())` when there is no entry. Returns `Err` for any other failure. Updates `last_error` on both outcomes.

`set_secret`, `get_secret` and `delete_secret` block the calling thread until the keyring responds. The starter's own settings demo runs the crate-private `*_blocking` variants from a background task; see `spawn_keyring_demo` in `src/features/pages/settings/dev_sections/runtime_sections.rs`.

## Error types

```rust
#[derive(Debug, thiserror::Error)]
pub enum SecureStorageError {
    EntryCreation { service: String, key: String, reason: String },
    SetFailed { service: String, key: String, reason: String },
    GetFailed { service: String, key: String, reason: String },
    DeleteFailed { service: String, key: String, reason: String },
}
```

Each variant carries the service, the key, and a reason string. The reason is a string, not `keyring::Error`, so the enum compiles on wasm, where the keyring crate is absent.

## The reference pattern: opaque IDs in SQLite

Keep references in the database and values in the keyring. The starter's auth module does not use a reference table. It saves each provider's token JSON in the keyring under the service `gpui-starter.auth`, keyed by provider ID.

Table and column names in the sample are illustrative. The starter has no `secret_refs` table.

```sql
-- WRONG: secret value in the database
INSERT INTO environments (name, api_token) VALUES ('prod', 'sk-abc123');

-- CORRECT: opaque reference in the database
INSERT INTO secret_refs (id, service, key) VALUES (?, 'gpui-starter', 'prod-api-token');
-- actual value lives in the OS keyring under service='gpui-starter', key='prod-api-token'
```

To read a secret, load the reference row, then call `get_secret` with the stored service and key. The [architecture guide](/docs/architecture/) covers the rule in its Secrets section.

## Using secrets in a view

```rust
use crate::secure_storage;

fn save_api_token(token: &str, window: &mut Window, cx: &mut Context<SettingsView>) {
    let message = match secure_storage::set_secret(
        "gpui-starter",
        "api-token",
        token,
        cx,
    ) {
        Ok(()) => "API token saved to keyring".to_string(),
        Err(err) => format!("Failed to save token: {err}"),
    };
    window.push_notification(message, cx);
}

fn load_api_token(cx: &mut Context<SettingsView>) -> Option<String> {
    secure_storage::get_secret("gpui-starter", "api-token", cx)
        .ok()
        .flatten()
        .map(|s| s.to_string())
}
```

This sample makes the keyring calls on the UI thread. In an app, run them from a background task.

`set_secret` updates `last_error`, so the diagnostics page shows a failed write without extra wiring.

## Logging policy

Every operation logs through `tracing` with the target `gpui_starter::secure_storage`. Log lines carry the `service` and `key` fields and never the value:

```rust
tracing::info!(
    target: "gpui_starter::secure_storage",
    service,
    key,
    "secret written"
);
```

New code that touches secrets follows the same rule: log the identifier, not the payload.

## Testing without the OS keyring

The module exposes free functions, so a test cannot swap them out. Put a trait in front of the calls, as `gpui-auth` does with `TokenStore` and the app's `KeyringStore` in `src/services/auth.rs`. Give tests an in-memory implementation of the trait.

For UI tests, set a `SecureStorageSnapshot` global with `available: false` to exercise the degraded path.

The `keyring_store` tests in `src/services/auth.test.rs` use the real OS keyring and skip when the probe reports it unavailable.

## Keep secrets out of exported config

The starter has no config export. If you add one:

1. Replace secret values with placeholders, or omit them.
2. Store only the service and key pair, so the imported config can rebind secrets on the target machine.
3. Never log raw secret values.
