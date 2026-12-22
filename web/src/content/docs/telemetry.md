---
title: "Opt-in telemetry for Rust desktop apps (OTLP)"
label: Telemetry
description: "How gpui-starter handles telemetry: off by default, local logging, an OTLP exporter behind a feature flag, consent, and why no events are exported yet."
---

Telemetry lives in `src/services/telemetry/mod.rs`, with the sinks in `sink.rs`. Import it as `use crate::telemetry;`. It starts disabled. A mode is enabled only when `set_mode` is called with `consented` set to `true`.

## How it works

Telemetry uses a `TelemetrySink` trait with three implementations:

| Sink | Mode | What happens |
|------|------|-------------|
| `DisabledSink` | `Disabled`, or any mode with `consented` set to `false` | Every call returns `Ok(())`. Nothing is logged or exported. |
| `LocalSink` | `LocalOnly` | Events are logged at `debug` and errors at `warn` through `tracing`. No network calls. |
| `RemoteSink` | `Remote` | Calls are logged through `tracing`. Traces are exported over OTLP only with the `otlp` feature. See Remote below. |

`set_mode` swaps the sink each time it runs. No restart is needed.

## Telemetry modes

```rust
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TelemetryMode {
    #[default]
    Disabled,
    LocalOnly,
    Remote,
}
```

**Disabled** is the default. Calls succeed and record nothing, but `events_recorded` still increases.

**LocalOnly** writes events and errors to the `tracing` subscriber. The subscriber writes to stdout and to a daily `gpui-starter.log` file in the app's logs folder. The filter reads `RUST_LOG` and adds the defaults in `src/services/logging.rs`, which enable `gpui_starter=trace`.

**Remote** exports traces over HTTP/Protobuf, and only in builds with `otlp`:

- The exporter posts to `{endpoint}/v1/traces`. The endpoint is a base URL.
- The exporter needs the app's Tokio runtime. Without one, it is not installed.
- Without `otlp`, no exporter is installed. With consent, `set_mode` sets `last_error`, and each record call fails without being counted.
- Record calls create no spans. They only write `tracing` lines, so `record_event` and `record_error` send no event data to the collector.

## Initialization

Call `telemetry::initialize(cx)` at startup, before any code that records events. `src/app/init.rs` does this.

`initialize` installs the `TelemetrySnapshot` and `TelemetryRuntime` globals. It then reads `telemetry_mode` from the app config. If the saved mode is not `Disabled`, it calls `set_mode` with `consented` set to `true`. Consent is not saved, so a saved non-disabled mode is re-enabled on every launch without asking the user again.

## Setting the mode

```rust
use crate::telemetry::{self, TelemetryMode};

// User consented and picked local-only logging
telemetry::set_mode(TelemetryMode::LocalOnly, true, None, cx);

// User wants remote export to a custom collector
telemetry::set_mode(
    TelemetryMode::Remote,
    true,
    Some("https://telemetry.example.com:4318"),
    cx,
);

// User opted out
telemetry::set_mode(TelemetryMode::Disabled, false, None, cx);
```

The `endpoint` argument is used only in `Remote` mode. Pass `None` to use the resolution order under [Endpoint resolution](#endpoint-resolution). The argument is not saved. After a restart, a saved `Remote` mode uses the environment variable or the default endpoint.

**Warning:** `set_mode` saves the mode to the config even when `consented` is `false`. The next launch then re-enables that mode with consent. Pass `false` only with `TelemetryMode::Disabled`.

## Recording events and errors

```rust
telemetry::record_event("settings_test_event", cx);
telemetry::record_error("settings_test_error", cx);
telemetry::set_user_property("segment", "beta", cx);
```

A successful call increments `events_recorded` and clears `last_error`. A failed call sets `last_error` and does not increment the count.

## Flushing and shutdown

```rust
telemetry::flush(cx);     // safe to call repeatedly
telemetry::shutdown(cx);  // call once, at app exit
```

- `flush` runs on the background executor and returns before the export finishes. Its result is written to `last_error`.
- With `otlp`, `flush` calls `force_flush` on the tracer provider, which keeps running. Without a provider, `flush` succeeds in `Disabled` and `LocalOnly`. In `Remote`, it fails and sets `last_error`.
- `shutdown` flushes, then shuts down the global OpenTelemetry tracer provider. The app calls it from `src/app/init.rs` on shutdown.

## Reading telemetry state

`telemetry::snapshot(cx)` returns a clone of the `TelemetrySnapshot` global, or the default values if the global is not set.

### TelemetrySnapshot fields

| Field | Type | Description |
|-------|------|-------------|
| `compiled` | `bool` | `true` when built with the `otlp` feature. `standard` and `full` do not enable it. |
| `consented` | `bool` | Set by `set_mode`. Startup restore sets it to `true` when a non-disabled mode is saved. |
| `enabled` | `bool` | `consented && mode != Disabled`. The effective on/off state. |
| `mode` | `TelemetryMode` | Current mode. |
| `endpoint_redacted` | `Option<String>` | Host and port, with the path replaced by `/…` (for example `telemetry.example.com:4318/…`). `None` until `set_mode` runs. Filled in every mode, including `Disabled`. |
| `events_recorded` | `u64` | Count of record calls that returned `Ok`. Not reset by mode changes. Includes calls made while disabled. |
| `last_error` | `Option<String>` | Last failure from exporter install in `set_mode`, a record call, or a flush. Cleared by the next successful record call, flush, or `set_mode`. |

## Endpoint resolution

`set_mode` resolves the endpoint in this order. Empty values are skipped.

1. The `endpoint` argument.
2. The `OTEL_EXPORTER_OTLP_ENDPOINT` environment variable. It is read on each `set_mode` call.
3. `http://localhost:4318`.

```rust
// Explicit endpoint
telemetry::set_mode(TelemetryMode::Remote, true, Some("https://my-collector:4318"), cx);

// Let the env var or default decide
telemetry::set_mode(TelemetryMode::Remote, true, None, cx);
```

The endpoint is a base URL. The exporter appends `/v1/traces`.

## Cargo feature: `otlp`

The root `Cargo.toml` defines the feature:

```toml
[features]
otlp = ["dep:opentelemetry-otlp", "dep:opentelemetry_sdk"]
```

`otlp` is off by default and is not part of `standard` or `full`. It enables `opentelemetry-otlp` (with `http-proto` and `reqwest-client`) and `opentelemetry_sdk` (with `rt-tokio` and `trace`). Versions are set in `Cargo.toml`.

```bash
cargo build --features otlp
```

## Capability system integration

Each `set_mode` call, record call, and flush updates the `telemetry` capability (`Capability::TELEMETRY`) in the app-wide registry:

- `supported` is `compiled`.
- `enabled` is `enabled`.
- `degraded` is `true` when `last_error` is set.
- `reason` is `telemetry disabled until consent` when `consented` is `false`.
- `last_error` is copied from the snapshot.

The diagnostics page shows this status. See [Diagnostics](/docs/diagnostics/).

## Custom sinks

The `TelemetrySink` trait has four methods:

```rust
pub trait TelemetrySink: Send + Sync {
    fn record_event(&self, name: &str) -> Result<(), TelemetryError>;
    fn record_error(&self, error: &str) -> Result<(), TelemetryError>;
    fn set_user_properties(&self, key: &str, value: &str) -> Result<(), TelemetryError>;
    fn flush(&self) -> Result<(), TelemetryError>;
}
```

There is no registration API. `set_mode` picks the sink with a match on `(mode, consented)`. To add a sink, add a `TelemetryMode` variant and a match arm in `set_mode` in `src/services/telemetry/mod.rs`.

## Testing

`src/services/telemetry.test.rs` covers endpoint resolution, endpoint redaction, and `RemoteSink` with and without `otlp`. Its `FakeSink` has `fail_record` and `fail_flush` flags for forcing errors. Tests install a sink by setting the `TelemetryRuntime` global, then check `snapshot(cx)` and the capability. See [Testing](/docs/testing/) for the GPUI test harness.

## Related docs

- [Architecture](/docs/architecture/): GPUI entity and async patterns.
- [Testing](/docs/testing/): GPUI test harness and `TestAppContext`.
- [Diagnostics](/docs/diagnostics/): runtime telemetry rows and capability status.
