---
title: "Opt-in telemetry for Rust desktop apps"
description: "Design privacy-first telemetry in a Rust desktop app: off by default, consent checked before any sink exists, a local-only mode and optional OpenTelemetry."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, telemetry, privacy]
draft: false
---

Privacy-first telemetry in a desktop app means it is off until the user turns it on, the code cannot send anything without consent, and you can list every event it records. In Rust, a small trait with a "disabled" implementation covers most of this.

The code is from [gpui-starter](https://github.com/freeoxide/gpui-starter), in `src/services/telemetry/`. One limit up front: the starter's remote mode sets up an OpenTelemetry exporter but does not yet turn events into spans, so **no event data reaches a collector**. The [telemetry docs](/docs/telemetry/) describe the current state.

## Start with telemetry off

```rust
pub enum TelemetryMode {
    Disabled,
    LocalOnly,
    Remote,
}
```

`Disabled` is the default. The user changes it in the developer section of Settings, and the choice is saved in `state.json` and restored on the next launch.

## Put a trait in front of the backend

```rust
pub trait TelemetrySink: Send + Sync {
    fn record_event(&self, name: &str) -> Result<(), TelemetryError>;
    fn record_error(&self, error: &str) -> Result<(), TelemetryError>;
    fn set_user_properties(&self, key: &str, value: &str) -> Result<(), TelemetryError>;
    fn flush(&self) -> Result<(), TelemetryError>;
}
```

The rest of the app calls `telemetry::record_event("name", cx)` and never sees which sink is active. There are three:

| Mode | Sink | What it does |
|---|---|---|
| `Disabled` | `DisabledSink` | Discards everything |
| `LocalOnly` | `LocalSink` | Writes to the app's log through `tracing` |
| `Remote` | `RemoteSink` | Sets up OTLP export; events currently go to the log only |

## Check consent where the sink is created

```rust
match (&mode, consented) {
    (TelemetryMode::Disabled, _) | (_, false) => Arc::new(DisabledSink),
    (TelemetryMode::LocalOnly, true) => Arc::new(LocalSink),
    (TelemetryMode::Remote, true) => Arc::new(RemoteSink::new(&resolved, runtime)),
}
```

This is shortened from `set_mode`. Without consent, no other sink exists to call. A check at each call site is easier to forget.

It is a runtime check on a `bool`, not a guarantee from the type system. The starter treats a saved mode as consent on the next launch. If you copy this, save the mode only after the user agrees, and store the consent date and the version of the text they agreed to.

## Offer a local-only mode

`LocalSink` writes lines like this and opens no connection:

```rust
tracing::debug!(target: "gpui_starter::telemetry", event = %name, "local telemetry event");
```

You can develop without a collector. A user can also turn it on, reproduce a bug, read the log, and decide whether to send it to you.

## Compile the network code out

Export needs the `otlp` Cargo feature, which is in neither the `standard` nor the `full` set:

```bash
cargo run --features otlp
```

Without it, choosing Remote reports that OTLP is not compiled in. With it, the endpoint comes from `OTEL_EXPORTER_OTLP_ENDPOINT`, or `http://localhost:4318` if that is unset, and `/v1/traces` is added.

To send real data, create a span in `RemoteSink::record_event` with the installed tracer provider. Then run a local collector and look at exactly what arrives before you ship.

## Keep events coarse

An event should be a fixed name that you chose, with no user content. The starter records four:

- `app_runtime_initialized`
- `app_shutdown_requested`
- `settings_test_event` and `settings_test_error`, from test buttons in Settings

When you add your own, leave out file paths, window titles, search text, clipboard contents and hardware identifiers. Be careful with `record_error`: an error message can contain a path or a URL with a token. Send a category instead of the message.

A collector also sees the sender's IP address, even if you never record it. Say so in your privacy policy, and configure the server not to keep it.

## Show the user what is happening

The Diagnostics page shows the mode, whether consent was given, the number of events recorded, the last error and the endpoint. The endpoint is cut to its host, because a full URL can include a key:

```text
https://telemetry.example.com/v1?key=abc  ->  telemetry.example.com/…
```

Telemetry also registers in the app's capability list, so a failed exporter appears as degraded and not as a silent failure.

## Flush on shutdown

Batched spans are lost if the process exits first. On quit, the starter flushes the sink and then shuts down the tracer provider. Put a time limit on this in your app, so an unreachable collector cannot keep it from closing.

## Test the consent rule

The tests in `src/services/telemetry.test.rs` use a small `FakeSink` and cover the default mode, saving and restoring it, and setting Remote without consent. If you write one test yourself, make it that last one: ask for Remote with `consented = false`, then assert that telemetry is not enabled.

## What opt-in costs you

Most people will not opt in, so the numbers do not represent all users. Coarse events also cannot tell you why someone gave up on a screen. Interviews and bug reports answer that better.

Crash reports are a separate decision with separate data. See [crash reporting in Rust desktop apps](/blog/rust-desktop-crash-reporting/).
