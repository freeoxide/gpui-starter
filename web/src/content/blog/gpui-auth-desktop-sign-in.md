---
title: "Desktop sign-in in Rust with gpui-auth: PKCE, deep links and keyring storage"
description: "How gpui-starter structures desktop authentication in gpui-auth: public-client OAuth with S256 PKCE, deep-link callbacks, email and password seams, SecretString zeroization, and OS keyring persistence."
date: 2026-12-19
tags: [Rust, GPUI, authentication, keyring, security]
draft: false
---

Browser redirects, OS credential stores, refresh timers, and UI state all collide in desktop sign-in. Stuffing that inside views makes flows awkward to test and easy to leak into logs. [gpui-starter](https://github.com/freeoxide/gpui-starter) keeps auth in a separate crate, `crates/gpui-auth`, with a thin adapter in `src/services/auth.rs`.

## Separate the auth crate from the host

`gpui-auth` has no UI and does not import `gpui_starter`. It owns `TokenSet`, PKCE and state helpers, the `TokenStore` and `AuthProvider` traits, `InMemoryStore`, a feature-gated `MockProvider`, and the `AuthController` entity. You can test state transitions, error paths, and token storage without opening a window or touching the OS keyring.

`src/services/auth.rs` connects that crate to the app:

| Piece | What it does |
| --- | --- |
| `AuthHandle` | Stores `Entity<AuthController>` and its subscriptions as a GPUI global |
| State observer | Maps `AuthState` (`SignedOut`, `SigningIn`, `SigningUp`, `SignedIn`, `Error`) to `SessionState` |
| Event subscriber | Opens `AuthEvent::AuthorizationRequested { url }` in the system browser and logs `AuthEvent::FlowFailed` |
| Refresh task | Calls `controller.refresh_if_needed(120, cx)` every 60 seconds |
| Startup | Calls `controller.restore(cx)` to load any saved `TokenSet` |

`AuthIo` holds the `reqwest::Client` plus an optional `Arc<tokio::runtime::Runtime>` on native targets. HTTP providers drive their futures on tokio through `AuthIo::drive`. Passing `None` awaits directly on the GPUI executor, which keeps tests and mocks simple.

## Native apps are public clients

Neither `FlowLaunch` nor `TokenSet` carries a client secret. Under RFC 8252 §8.5, desktop binaries are public clients because anyone can pull a compiled secret out of the file. Browser flows rely on S256 PKCE and an unpredictable `state` value from `crates/gpui-auth/src/pkce.rs`:

```rust
use base64::Engine as _;
use sha2::Digest as _;

let pkce = gpui_auth::PkcePair::generate()?;
let challenge = pkce.challenge();
let state = gpui_auth::random_state()?;
```

Both the verifier and `state` come from 32 random bytes via `getrandom`, encoded as URL-safe base64 without padding. `authorize_challenge` hashes the verifier with SHA-256 and uses the same encoding. `PkcePair` wraps the verifier in `SecretString` and only hands it over through `expose_verifier()` during the code exchange.

## Validate deep-link callbacks

Single-instance forwarding hands incoming links like `gpui-starter://auth/callback?code=...&state=...` to the running app (see [single-instance setup](/docs/single-instance/) and [single-instance IPC](/blog/single-instance-rust-app/)). In `src/services/auth.rs`, `handle_callback_link` checks for `APP_URL_SCHEME`, host `"auth"`, and first path segment `"callback"`, then calls `controller.complete_callback(link, cx)`. Everything else falls through to [routing](/docs/routing/).

`AuthController::complete_callback` pulls the pending `FlowLaunch` once and validates it before calling the provider:

```rust
if redirect.state.as_deref() != Some(launch.state.expose()) {
    self.on_flow_failed(AuthError::StateMismatch, cx);
    return;
}
```

| Condition | Error |
| --- | --- |
| No pending launch | `AuthError::NoPendingFlow` |
| Provider returned an `error` query parameter | `AuthError::ProviderDenied` |
| `state` does not match the launch value | `AuthError::StateMismatch` |

A state mismatch stops the flow before any token exchange runs.

## Zeroize secrets and redact logs

In `crates/gpui-auth/src/token.rs`, `access_token`, `refresh_token`, and `id_token` live inside `SecretString(String)` with `#[derive(ZeroizeOnDrop)]`. Dropping a value wipes its backing buffer, `Debug` prints `SecretString("[redacted]")`, and reading the raw string requires calling `expose()`.

`TokenSet::redacted_summary()` leaves tokens out and formats `provider_id`, `token_type`, optional `scope`, `expires_at`, `account_id`, and `account_email`. Log files still contain account ids and emails, so treat them as personal data.

## Email, password, and injected clocks

Alongside `AuthProvider`, `crates/gpui-auth/src/email.rs` defines the credential traits for non-browser sign-in:

| Type | Role |
| --- | --- |
| `AuthBackend` | App-owned backend whose `sign_up`, `sign_in`, and `refresh` take `now_unix: i64` |
| `PasswordAuth` | Narrower trait the controller calls for `sign_up_with_password` and `sign_in_with_password` |
| `EmailPasswordProvider` | Wraps an `AuthBackend` and a clock closure, registers as `"email"`, uses `RefreshPolicy::ReuseUntilDead`, and returns `AuthError::NoBrowserFlow` from `start_flow` and `complete_callback` |

`gpui-auth` never reads the system clock. `TokenSet::is_expired(now_unix)` and `TokenSet::needs_refresh(now_unix, margin_secs)` accept the timestamp directly, and the host passes `clock: Arc<dyn Fn() -> i64 + Send + Sync>`. Expiry and refresh tests run without sleeps or fake OS timers. Without a clock installed, `refresh_if_needed` logs a warning and skips.

On native targets, the reference backend is `DemoBackend` (`crates/gpui-auth/src/demo_backend.rs`). It hashes passwords with Argon2id (8 MiB memory, 2 iterations, 1 lane by default, lowerable via `with_params` in tests). Access tokens are 32 random bytes valid for 900 seconds (`ACCESS_TTL_SECS`), and sessions expire after 30 days. Users and sessions stay in memory only, so a restart restores `SignedIn` from the keyring until `refresh_if_needed` hits `AuthError::RefreshRejected`.

## Native keyring vs. wasm memory

`src/services/auth.rs` picks the `TokenStore` and runtime setup at compile time:

| Concern | Native | Wasm |
| --- | --- | --- |
| `TokenStore` | `KeyringStore` (OS keyring) | `InMemoryStore` (lost on reload) |
| Executor | Tokio via `AuthIo::runtime` | Direct await on GPUI executor |
| HTTP | `reqwest` with 15 s fallback timeout | `reqwest` with `json` feature only |
| Randomness | OS entropy via `getrandom` | `getrandom` with `wasm_js` |
| Providers | `EmailPasswordProvider` + `DemoBackend` | `MockProvider` (`mock-provider` feature) |

`KeyringStore` writes each `TokenSet` as JSON under service `"gpui-starter.auth"`, keyed by `provider_id`, using the wrappers in `src/services/secure_storage.rs`. A corrupt JSON row logs a warning and counts as signed out. Deletion maps `SecureStorageError::DeleteFailed` to `Ok(())` because `keyring` reports `NoEntry` as an untyped delete failure string.

macOS stores tokens in Keychain Services, Windows uses Credential Manager, and Linux uses kernel keyutils (which clears on reboot). For platform behavior and degraded mode checks, see [secure storage](/docs/secure-storage/) and [credential storage patterns](/blog/secure-credential-storage/).
