# Security and privacy

What the app stores, what it sends over the network, how updates are verified, and which sockets it opens. To report a vulnerability, see [SECURITY.md](../SECURITY.md).

## Sign-in tokens

Desktop builds store sign-in tokens in the OS credential store through the `keyring` crate and its native backends (`Cargo.toml`): the macOS Keychain, the Windows Credential Store, and the Linux kernel keyutils store. Each provider gets one row: service `gpui-starter.auth`, key the provider id, value the token set as JSON (`src/services/auth.rs`).

Keyutils lives in kernel memory, so on Linux a saved sign-in does not survive a reboot.

A corrupt row reads as signed out. Sign-out deletes the row. There is no plaintext fallback; without a keyring, the secure-storage capability reports an error (`src/services/secure_storage.rs`).

`state.json` in the config directory holds settings, not credentials.

On wasm there is no keyring: tokens stay in memory and are lost on reload.

The built-in email/password backend (`crates/gpui-auth/src/demo_backend.rs`) is an in-memory demo with no server. Nothing persists across restarts. Replace it before shipping anything real.

## auth-providers.json

Social login (Google, GitHub, OIDC) reads `auth-providers.json` from the config directory, or from `$GPUI_AUTH_PROVIDERS` when set (`src/services/auth_social/config.rs`). You write the file; the app only reads it. It holds client secrets.

- Run `chmod 600` on the file. On Unix the app warns unless the mode is exactly `0600`. Windows has no equivalent check.
- A file larger than 64 KiB is not read, and social login stays unconfigured.
- The default redirect is loopback, `http://127.0.0.1:{port}/`. The port is random for each sign-in, so the provider must accept any port on a loopback redirect. `"redirect": "scheme"` uses `gpui-starter://auth/callback` instead and needs an OS handler registered for the scheme. On Windows the app registers one only when built with `platform-pack`.

## Telemetry

Telemetry is disabled by default. Settings offers three modes: disabled, local-only, and remote. The chosen mode is saved in `state.json` and applied on startup (`src/services/telemetry/mod.rs`).

- Local-only writes event names, error strings and user properties to the app log. It sends nothing.
- Remote needs a build with the `otlp` feature. Without it, remote mode reports an error and events stay local. With it, the app installs an OTLP trace exporter, but no code creates spans yet. Events still go only to the app log, and nothing is exported.
- The endpoint is `OTEL_EXPORTER_OTLP_ENDPOINT` when set, otherwise `http://localhost:4318`. The Settings buttons set the mode only, not the endpoint. The exporter is configured for `{endpoint}/v1/traces`.

## Logs

Restoring a saved sign-in logs `TokenSet::redacted_summary` at info level. It hides the tokens but includes the account id and email, so treat log files as personal data.

## Crash reports

A panic writes a JSON report to `crash_reports/` in the data directory. It holds the panic message, a backtrace, the app version, OS, architecture and up to 20 recent errors. The home directory path is replaced with `~`. The next launch copies pending reports into SQLite.

Reports are uploaded only by builds compiled with `GPUI_CRASH_REPORT_URL`, which the release workflow does not set. Such a build sends them by HTTP POST on the launch after a crash and at quit. The telemetry setting does not control this upload (`src/services/crash_report.rs`).

## Connectivity check

Desktop builds send a GET request to `https://example.com` at startup to detect whether the machine is online (`src/services/connectivity.rs`).

## Updates

The updater is behind the `updater` feature, which is off by default and absent from release builds.

The updater's Ed25519 public key is compiled in from `src/services/updater_public_key.bin`. The matching private key is the `UPDATE_SIGNING_KEY` CI secret (`.github/workflows/release.yml`). A signature is base64 Ed25519 over the artifact's SHA-256 (`src/services/updater/apply.rs`). For how the manifest is built and signed, see [releasing.md](releasing.md#update-manifest).

- Verification happens at swap time. A pending-swap marker must carry a signature, and the file it names must verify against the pinned key before it replaces the running binary. A marker with no signature, a bad signature, or a version not newer than the running app is deleted and refused.
- The manifest is not signed. A compromised manifest host can claim any version; the pinned key is what stops an untrusted binary from installing.
- Automatic checks need two things: the `update_check_on_startup` setting, which defaults to off, and a manifest URL baked in at compile time through `GPUI_UPDATE_MANIFEST_URL`. Without the URL, the build uses a placeholder and never polls. With both set, the app checks 5 seconds after startup and then every 4 hours.
- This tree only detects and reports an available update. The manifest's `platforms` map is parsed but never read, and no code downloads an artifact or writes the swap marker. Staging is in the app-owned `updates/` directory under the data directory.

## Local listeners

The app opens two local sockets, both scoped to the local machine.

- OAuth redirect capture. During social sign-in, a listener binds `127.0.0.1` on a random port and answers 404 until it gets a request with `code=` or `error=`. It answers that one with a short HTML page and exits. It gives up after 300 seconds (`src/services/auth_social/loopback.rs`).
- Single-instance forwarding. A second launch sends deep links and commands to the running instance over a socket: a namespaced socket (abstract on Linux, named pipe on Windows), or else a socket file in the user's cache directory, or a per-user `0700` directory under the temp dir. The name is world-bindable, so both ends check the peer's effective uid on Unix and reject another account's socket (`src/platform/process/single_instance.rs`).

The app opens no other listening sockets.

`demo/collab-server` is a separate demo binary, not part of the app. It is a socket.io relay behind the shared-canvas page. It binds `127.0.0.1:3001` by default, which is the address the canvas page dials. `COLLAB_HOST=0.0.0.0` exposes it to the network. It has no authentication: anyone who can reach the port can join the board and broadcast ops and cursors. Keep it on loopback unless the network is trusted.
