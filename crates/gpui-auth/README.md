# gpui-auth

Auth foundation for GPUI apps: the `TokenSet` model, PKCE and state helpers, the `TokenStore` and `AuthProvider` traits with in-memory and scripted implementations, and the `AuthController` entity that runs sign-in flows. No UI. The host wires it up in `src/services/auth.rs`.

## Usage

```rust
use std::sync::Arc;
use gpui_auth::{AuthController, AuthIo, InMemoryStore, MockProvider};

let io = AuthIo {
    http: reqwest::Client::new(),
    runtime: None, // native: Some(rt) for real providers; None awaits directly
};
let controller = cx.new(|cx| {
    AuthController::new(
        Arc::new(MockProvider::new()),
        Arc::new(InMemoryStore::new()),
        io,
        cx,
    )
});
controller.update(cx, |c, cx| c.start_sign_in(cx));
```

`MockProvider` requires the `mock-provider` feature. On wasm, `AuthIo` has only `http`.

The host routes `gpui-starter://auth/callback` links to `complete_callback(link, cx)`. The controller handles state matching, exchange, persistence and sign-out.

## Email and password

`email.rs` adds the credential seams:

- `AuthBackend` is the app-owned backend. `sign_up`, `sign_in` and `refresh` take `now_unix`.
- `PasswordAuth` is the interface the controller calls.
- `EmailPasswordProvider` has id `"email"`, the `ReuseUntilDead` refresh policy, and a `start_flow` that returns `NoBrowserFlow`.

The controller adds `sign_up_with_password`, `sign_in_with_password` and `refresh_if_needed`. Password calls fail with `PasswordAuthUnavailable` until the host registers a provider. Without a clock, `refresh_if_needed` logs a warning and skips:

```rust
let backend: Arc<dyn AuthBackend> = Arc::new(DemoBackend::new());
let clock: Arc<dyn Fn() -> i64 + Send + Sync> =
    Arc::new(|| chrono::Utc::now().timestamp());
let provider = Arc::new(EmailPasswordProvider::new(backend, clock.clone()));
controller.update(cx, |c, _| {
    c.enable_password(provider.clone() as Arc<dyn PasswordAuth>);
    c.set_clock(clock);
});
```

`DemoBackend` is the native reference backend, with id `"demo"`. It hashes passwords with Argon2id (`v1$b64url(salt)$b64url(hash)`, 8 MiB and 2 passes by default) on `spawn_blocking` when a tokio runtime is current, and inline otherwise. `with_params` lowers the cost for tests. Access tokens are `demo-access-{b64}` values from 32 random bytes, valid for 900 s. Sessions last at most 30 days. Refresh keeps the refresh token, and revoke is idempotent.

Demo caveats:

- Users and sessions live in process memory. After a restart, the persisted `TokenSet` restores `SignedIn` until `refresh_if_needed` returns `RefreshRejected`. Sign in again to recover.
- `verified` is always `false`. Nothing is sent.

## Security rules

- Tokens live in the `TokenStore` and, while in use, in `TokenSet` values. Secret fields are `SecretString`, which zeroizes on drop and prints as `[redacted]`. Log `TokenSet::redacted_summary`, never the fields. The summary still includes the account id and email.
- `FlowLaunch` carries `state` and an optional S256 `PkcePair`. A callback whose `state` differs from the launch value fails with `StateMismatch`.
- Neither `FlowLaunch` nor `TokenSet` has a client-secret field. Native apps are public clients (RFC 8252 §8.5), so a secret shipped in the binary is not confidential.
- The crate reads no clock. Expiry checks take `now_unix`, and the host injects the clock.

Where tokens are stored on each platform is covered in [docs/security.md](../../docs/security.md).

## Wasm posture

| Concern | Behavior |
| --- | --- |
| Store | `InMemoryStore`. Tokens are lost on reload. |
| Executor | Provider futures run on the GPUI executor. `AuthIo::drive` awaits directly, with no tokio. |
| Randomness | `getrandom` with the `wasm_js` backend. |
| HTTP | `reqwest` with the `json` feature only. |
| Providers | The host installs the scripted mock provider. The password backend is native only. |

Native hosts pass the tokio runtime in `AuthIo::runtime` so reqwest futures run on tokio. `None` awaits directly and is for tests and mocks.

## Packaging

- The crate sets `publish = false`.
- It must not import the app: `grep -rn gpui_starter crates/gpui-auth/src` prints nothing.
- The root manifest enables `mock-provider`. The wasm branch of `src/services/auth.rs` uses `MockProvider`, so removing the feature also means changing that file.
