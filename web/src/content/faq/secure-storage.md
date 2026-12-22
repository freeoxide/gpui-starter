---
question: "How do I store passwords and API keys in a Rust app?"
description: "Store them in the OS credential store, not in SQLite or config files. gpui-starter wraps the keyring crate for macOS, Windows and Linux."
category: "Features"
order: 13
---

Put secrets in the OS credential store, not in SQLite, JSON config, or logs. Use `secure_storage::set_secret`, `get_secret` and `delete_secret`. The module wraps the [`keyring`](https://crates.io/crates/keyring) crate (v3.6.3).

```rust
use crate::secure_storage;

secure_storage::set_secret("gpui-starter", "api-token", &token, cx)?;

// Ok(None) when no entry exists
let value = secure_storage::get_secret("gpui-starter", "api-token", cx)?;
```

The full API is in the [secure storage guide](/docs/secure-storage/).

## Why not encrypt the secret in the database?

The app must be able to read the decryption key. If the key sits on the same disk, anyone who can copy the app data folder can decrypt the secret. The OS store is separate, so copying that folder does not expose secrets.

## What the database stores

Store a reference (service and key) in SQLite and look up the value when you need it. Never put a secret value in a table or an export file.

## Availability

`secure_storage::initialize(cx)` runs at startup. It only checks that a keyring entry can be created for `gpui-starter` / `availability-check`. It does not read or write a credential, so a passing check does not prove access.

If the check fails, the `secure_storage` capability is reported as an error and the diagnostics page shows it. The module does not fall back to writing secrets to disk. Handle `Err` from `set_secret` and `get_secret`.

## Platform backends

| Platform | Backend |
|----------|---------|
| macOS | Keychain Services (`apple-native`) |
| Linux | Kernel keyutils (`linux-native`), cleared on reboot |
| Windows | Credential Manager (`windows-native`) |

On Linux, keyutils holds secrets in kernel memory only, so plan for the user to sign in or enter the key again after a reboot. The starter does not enable a persistent Linux backend.

The backend is chosen at compile time from the `keyring` features in `Cargo.toml`. Keep all three. A build without one of them falls back to keyring's mock store, which does not persist secrets. On wasm the module reports unavailable and every call returns an error.

The module is compiled only with the `auth-core` feature, which the `standard` default enables.

## Logging

Each call logs through `tracing` with the target `gpui_starter::secure_storage`. Log lines carry `service` and `key` and never the value. New code that touches secrets follows the same rule.

## Testing

The module exposes free functions, so tests cannot replace them. Put a trait in front of the calls, as the auth module does with `TokenStore` and `KeyringStore`. To exercise the degraded path in a GPUI test, set a `SecureStorageSnapshot` global with `available: false`.

The auth tests in `src/services/auth.test.rs` use the real OS keyring and skip when it is unavailable.
