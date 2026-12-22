---
title: "Rust keyring: store credentials in the OS keychain"
description: "Store API keys and OAuth tokens from a Rust desktop app with the keyring crate: feature flags, Linux persistence, error handling, tests and plaintext migration."
date: 2026-05-19
updated: 2026-12-22
tags: [Rust, security, keyring, desktop]
draft: false
---

Store desktop app credentials in the operating system's credential store, not in a config file or SQLite. In Rust, the [keyring](https://crates.io/crates/keyring) crate gives you one API for the macOS Keychain, the Windows Credential Manager and two Linux stores. You must turn on a feature for each platform. Without it, version 3 falls back to a mock store that saves nothing.

This post covers `keyring` 3.6.3, the version [gpui-starter](https://github.com/freeoxide/gpui-starter) uses. The starter's own API is in the [secure storage docs](/docs/secure-storage/).

## Why not a config file or SQLite

A JSON file and a SQLite database are both readable by any process running as the same user. SQLite does not encrypt by default. Backups and support bundles copy both.

Encrypting the value yourself moves the problem to the key. A key in the binary, in another file, or derived from the hostname can be recovered by anyone who can read the ciphertext.

The OS store manages that key for you. It does not protect you from everything: malware running as the user can often ask the store for secrets too.

## Enable a backend for each platform

```toml
[dependencies]
keyring = { version = "3.6.3", features = [
    "apple-native",
    "windows-native",
    "linux-native",
] }
```

`keyring` 3 has no default features. A platform with no matching feature compiles, and `set_password` returns `Ok`, but the value lives only in that one `Entry`. If your secrets vanish as soon as you create a new `Entry`, check the features first.

| Platform | Feature | Store |
|---|---|---|
| macOS | `apple-native` | Login keychain, as a generic password |
| Windows | `windows-native` | Credential Manager, as a generic credential |
| Linux | `linux-native` | Kernel keyutils, in memory |
| Linux | `sync-secret-service` or `async-secret-service` | Secret Service over D-Bus (GNOME Keyring, KWallet) |
| Linux | `linux-native-sync-persistent` or `linux-native-async-persistent` | Keyutils and Secret Service together |

## Choose a Linux store

Keyutils needs no daemon and works on headless machines, but a reboot clears it. Entries can also expire after the user logs out.

Secret Service survives reboots. It needs a D-Bus session and a running keyring daemon, and the synchronous feature needs the D-Bus library unless you enable `vendored`.

gpui-starter uses `linux-native` only, so a saved sign-in on Linux does not survive a reboot. If you need persistence, change the feature and handle a missing daemon.

## Set, get and delete a secret

An entry is identified by a service and a user name. Use a reverse-domain name for the service, so two apps do not collide.

```rust
use keyring::Entry;

fn main() -> keyring::Result<()> {
    let entry = Entry::new("com.example.myapp", "api-token")?;
    entry.set_password("example-secret")?;
    assert_eq!(entry.get_password()?, "example-secret");
    entry.delete_credential()?;
    Ok(())
}
```

`set_password` creates or replaces. Use `set_secret` and `get_secret` for bytes that are not UTF-8.

## Treat NoEntry as a normal result

On first launch there is no credential, and that is not a failure:

```rust
use keyring::{Entry, Error};

fn read_token() -> keyring::Result<Option<String>> {
    match Entry::new("com.example.myapp", "api-token")?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(Error::NoEntry) => Ok(None),
        Err(err) => Err(err),
    }
}
```

The other variants to know are `NoStorageAccess` (for example, a locked store), `PlatformFailure`, `BadEncoding`, `TooLong`, `Invalid` and `Ambiguous`. The enum is `#[non_exhaustive]`, so keep a catch-all arm.

Windows limits a credential to `CRED_MAX_CREDENTIAL_BLOB_SIZE`, and `keyring` measures passwords as UTF-16. A large token set can hit that limit and return `TooLong`. For large secrets, keep an encryption key in the store and the encrypted data in a file.

## Do not trust an availability probe

`Entry::new` only builds a handle. It can succeed when the store is locked or the daemon is missing. gpui-starter probes this way at startup, so its `secure_storage` capability means "the backend was constructed", not "a write will work".

Handle the error from the actual read or write. When a write fails, tell the user the credential was not saved and ask again next time. Do not fall back to a plaintext file.

## How gpui-starter wraps keyring

`src/services/secure_storage.rs` adds typed errors and logging that never includes the value. It needs the `auth-core` feature, which is on by default.

```rust
use gpui_starter::secure_storage;

secure_storage::set_secret("com.example.myapp", "api-token", token, cx)?;
let token = secure_storage::get_secret("com.example.myapp", "api-token", cx)?;
secure_storage::delete_secret("com.example.myapp", "api-token", cx)?;
```

`get_secret` returns `Ok(None)` for a missing entry, and `delete_secret` treats one as success.

These calls block, and the OS may show a prompt. Run them on a background task, as the demo in `src/features/pages/settings/dev_sections/runtime_sections.rs` does. Avoid touching the same entry from several threads at once: the `keyring` docs warn that the order is not guaranteed on Windows and Linux.

Sign-in tokens use the same module. `KeyringStore` in `src/services/auth.rs` saves each provider's token set as JSON under the service `gpui-starter.auth`.

## Keep references in the database

If the app has several accounts, store the list in SQLite and the secrets in the keyring:

```sql
CREATE TABLE integrations (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL
);
```

Use the row's `id` as the keyring user name. A copied database then reveals which integrations exist, but no tokens. An export can include these rows safely, and the import asks the user to sign in again. This table is an example; the starter does not have one. The [SQLite tutorial](/blog/sqlite-rust-desktop-tutorial/) shows how to add it as a migration.

## Move plaintext secrets into the keyring

Write to the keyring first, read the value back, and only then remove the old copy:

```rust
fn migrate_token(config: &mut Config) -> Result<(), Box<dyn std::error::Error>> {
    let Some(token) = config.api_token.clone() else {
        return Ok(());
    };
    let service = "com.example.myapp";
    keyring::Entry::new(service, "api-token")?.set_password(&token)?;
    if keyring::Entry::new(service, "api-token")?.get_password()? != token {
        return Err("keyring did not keep the token".into());
    }
    config.api_token = None;
    config.save()
}
```

`Config` stands for your own type. The second `Entry` matters: it catches a build that is using the mock store. Do not run this on Linux with keyutils only, because the next reboot would delete the only copy. The old value may still exist in backups, so rotate it if you can.

## Test without the real keychain

Install the mock builder before creating any entry:

```rust
keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
```

A mock value belongs to one `Entry`, so writing through one and reading through another gives `NoEntry`. For code that opens entries by name, put a trait in front instead. The `gpui-auth` crate does this with `TokenStore`, which has a keyring implementation and an in-memory one.

For update signing, input validation and dependency checks, see the [Rust desktop security guide](/blog/rust-desktop-security-guide/).
