---
question: "Does gpui-starter collect telemetry or tracking data?"
description: "No. Telemetry is off by default and sends no event data in any mode. Crash reports upload only if a build sets a crash endpoint at compile time."
category: "Advanced"
order: 18
---

No. Telemetry is off until you choose a mode, and no mode sends event data to a collector. Crash reports can leave the machine only in builds that set an upload URL. The app also makes one plain request at startup to check connectivity.

## Modes

- **Disabled** (default): record calls succeed and do nothing. They only bump an in-memory counter.
- **LocalOnly**: events go to the `tracing` log at `debug` and errors at `warn`, under the `gpui_starter::telemetry` target. Nothing leaves the machine.
- **Remote**: installs an OTLP exporter in builds with the `otlp` feature. The app creates no spans, so record calls send no event data. Without `otlp`, record calls fail and their events are dropped.

## Consent

Every mode other than Disabled needs `consented` set to `true` in `telemetry::set_mode`. Without it, the app uses a sink that discards everything.

Consent is not saved, but the mode is. A LocalOnly or Remote mode you chose stays on across restarts without a new prompt. Choose Disabled to turn it off.

## Crash reports

Each panic is saved on the machine: to a file first, then to SQLite on the next launch. If a build sets `GPUI_CRASH_REPORT_URL` at compile time, pending reports are uploaded to that URL with no consent prompt. Without the variable, nothing is uploaded. See [crash reporting](/docs/crash-reporting/).

## Connectivity check

At startup the app sends a GET request to `https://example.com` to see whether the network works. The request carries no app data. The Check Connectivity command repeats it. Change `probe_url` in `src/services/connectivity.rs`, or remove the `connectivity::check_now` call in `src/app/init.rs`.

## Local logs

The app writes daily log files to `logs/` in the [data directory](/faq/data-storage/), whatever the telemetry mode. They are not uploaded.

## Checking the state

The [diagnostics page](/faq/diagnostics/) shows the compiled flag, consent, enabled state, mode, endpoint host, last error and event count.

Endpoint resolution, the `otlp` feature and the sink API are in the [telemetry docs](/docs/telemetry/).

## Removing telemetry

Delete `src/services/telemetry/` and `src/services/telemetry.test.rs`. Then remove these callers:

- `pub mod telemetry;` in `src/services/mod.rs`, and `telemetry` in the import list in `src/lib.rs`
- the `telemetry::initialize`, `record_event` and `shutdown` calls in `src/app/init.rs`
- `dev_sections/telemetry_sections.rs` and its two calls in `src/features/pages/settings/mod.rs`
- the telemetry rows in `src/features/pages/diagnostics/`
- `Capability::TELEMETRY` in `src/runtime/capabilities.rs`
- optionally, the `telemetry_mode` field in `src/state/config_store.rs` and `TelemetryMode` in `src/state/records.rs`
- optionally, the `otlp` feature and its dependencies in `Cargo.toml`, and the `telemetry` paths in `modules.toml`
