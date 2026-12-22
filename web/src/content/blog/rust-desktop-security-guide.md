---
title: "Rust desktop app security: a practical guide"
description: "Secure a Rust desktop app: keychain storage, signed updates, untrusted input, dependency audits, crash report privacy and local IPC, with code examples."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, security, desktop]
draft: false
---

Safe Rust prevents most memory errors, but a desktop app still has to protect credentials, verify its updates, check untrusted input and watch its dependencies. This guide covers each one, and says what [gpui-starter](https://github.com/freeoxide/gpui-starter) does and does not do for you.

| Area | In gpui-starter |
|---|---|
| Credentials | OS store through `keyring`; no plaintext fallback |
| Updates | Ed25519 check before a staged swap; opt-in, and nothing downloads updates yet |
| SQL | Bound parameters with `rusqlite` |
| Crash reports | Local by default, home directory removed |
| Local IPC | Same-user check on Unix, size limits |
| Dependency audit | Not set up; add it yourself |
| Code signing | Needs your own certificates |

## Store credentials in the OS keychain

A token in a config file can be read by any process running as the user, and it ends up in backups. Use the macOS Keychain, Windows Credential Manager or a Linux keyring through the `keyring` crate.

```rust
let entry = keyring::Entry::new("com.example.myapp", "api-token")?;
entry.set_password(&token)?;
```

Enable a platform feature for each target. Without one, `keyring` 3 uses a mock store that saves nothing.

If the store is unavailable, report it and ask the user to sign in again. Do not encrypt a file with a key made from the hostname or user name: anyone who can read the file can work out the key. [Store credentials in the OS keychain](/blog/secure-credential-storage/) has the details.

A secret compiled into a desktop app is not secret either, because users have the binary. For OAuth, use PKCE, as the `gpui-auth` crate in the starter does.

## Verify updates before installing them

HTTPS protects the download, but not against a compromised server. Sign each release with a key that is not on that server, and put the public key in the app.

```rust
use ed25519_dalek::{Signature, Verifier as _, VerifyingKey};

fn verify(digest: &[u8], signature: &[u8; 64], public_key: &[u8; 32]) -> Result<(), String> {
    let key = VerifyingKey::from_bytes(public_key).map_err(|e| e.to_string())?;
    key.verify(digest, &Signature::from_bytes(signature))
        .map_err(|e| e.to_string())
}
```

An updater should refuse to install when:

- the signature is missing or wrong;
- the version is not newer than the running one, which blocks a downgrade to a vulnerable release;
- the file changed between verification and installation.

In the starter, `src/services/updater/apply.rs` checks the signature over the file's SHA-256 digest just before the swap, using the key in `src/services/updater_public_key.bin`. It refuses unsigned, badly signed and older versions. The manifest itself is not signed. The `updater` feature is opt-in, and no code downloads the update file yet. Replace the public key with your own before you ship. See the [auto-updater docs](/docs/auto-updater/).

Signing the update is separate from OS code signing. You also need an Apple Developer ID with notarization on macOS, and an Authenticode certificate on Windows, or users see warnings.

## Treat files, links and IPC as untrusted

A desktop app takes input from more places than its text fields: opened files, drag and drop, the clipboard, deep links, local sockets and servers.

**Deep links.** Any web page can open `myapp://...`. Parse the URL with the `url` crate, allow only known routes, and never let a link delete, send or run something without confirmation. The starter parses them in `src/shell/route.rs` and rejects path traversal.

**SQL.** Bind values, even in a local database:

```rust
conn.query_row(
    "SELECT value FROM kv_store WHERE key = ?1",
    [key],
    |row| row.get::<_, String>(0),
)?;
```

**Commands.** Pass arguments one by one with `std::process::Command::arg`. Do not build a string for `sh -c` or `cmd /C`.

**Paths.** When you unpack an archive or join a name from outside, reject `..` and absolute paths. `Path::join` with an absolute path replaces the base completely.

**Size.** Limit how much you read. The starter's IPC listener stops at 16 KiB per line.

Form checks help users correct mistakes, but the server must check again. The [form validation tutorial](/blog/form-validation-rust-tutorial/) covers the client side.

## Audit dependencies in CI

Every crate, including its build script, runs with your permissions. The [xz backdoor](https://www.openwall.com/lists/oss-security/2024/03/29/4), found in March 2024, showed that a trusted project's release files can be the attack.

[`cargo-audit`](https://github.com/rustsec/rustsec/blob/main/cargo-audit/README.md) compares `Cargo.lock` with the RustSec advisory database:

```bash
cargo install cargo-audit --locked
cargo audit
```

[`cargo-deny`](https://embarkstudios.github.io/cargo-deny/) checks advisories, licenses, duplicate versions and crate sources:

```toml
[advisories]
yanked = "deny"
unmaintained = "workspace"

[licenses]
allow = ["MIT", "Apache-2.0", "BSD-3-Clause", "ISC", "Unicode-3.0", "Zlib"]

[bans]
multiple-versions = "warn"
wildcards = "deny"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

Older examples set `vulnerability = "deny"` or `unlicensed = "deny"`. Both keys have been removed and now cause an error. Vulnerabilities always fail the check.

gpui-starter has neither tool in CI. It also depends on git forks, so `unknown-git = "deny"` needs an `allow-git` list there. Commit `Cargo.lock` and build releases with `--locked`.

## Keep secrets out of crash reports and logs

Panic messages can include whatever was passed to `panic!`, `expect` or `unwrap`, and backtraces include file paths. Backtraces do not include variable values.

- Do not put tokens or user content in error messages.
- Give secret types a `Debug` that prints `[redacted]`, as `SecretString` in `gpui-auth` does.
- Replace the home directory with `~`, which removes the user's account name.
- Keep reports local until the user agrees to send them.

The starter writes reports to disk and uploads them only if the build sets `GPUI_CRASH_REPORT_URL`. It does not ask the user first, so add a consent step if you set it. See [crash reporting in Rust desktop apps](/blog/rust-desktop-crash-reporting/).

## Restrict local sockets

If your app listens on a local socket or named pipe, other programs can connect. Limit message size and time, and check that the peer runs as the same user. For HTTP on loopback, such as an OAuth redirect, bind to `127.0.0.1`, check the `state` value, and close the listener after use.

A [single-instance lock](/blog/single-instance-rust-app/) prevents two copies from writing the same files. It is not a security boundary: a local attacker can take the lock first.

## Choose release settings for the right reason

Release builds turn off integer overflow checks. You can turn them back on:

```toml
[profile.release]
overflow-checks = true
```

`lto`, `strip` and `codegen-units` affect size and speed. Stripping symbols slows down a reverse engineer a little and makes your own backtraces worse. The starter keeps line tables and does not strip, so crash reports stay readable.

## Before each release

1. Run `cargo audit` and `cargo deny check`.
2. Check that a modified or unsigned update is refused.
3. Search logs and crash reports from a test run for tokens.
4. Confirm the package is signed: `codesign --verify --deep --strict` on macOS, `signtool verify /pa` on Windows.
5. Publish a way to report vulnerabilities. The starter has a `SECURITY.md`.
