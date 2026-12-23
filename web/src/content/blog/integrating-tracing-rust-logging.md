---
title: "Rust logging with tracing: console and daily files"
description: "Set up tracing in a Rust desktop app: log to the console and a daily file, filter with RUST_LOG, flush on exit, use spans, and avoid panic hook traps."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, logging, tracing]
draft: false
---

For logging in a Rust desktop app, use `tracing` with two output layers: one for the console during development, and one for a daily log file that users can send you. The file layer needs a guard that stays alive until the app exits, or the last lines are lost.

GPUI Starter sets this up in `src/services/logging.rs`.

## Log to the console and a file

```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
tracing-appender = "0.2"
```

```rust
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt as _, util::SubscriberInitExt as _};

fn init_logging(log_dir: &std::path::Path) -> WorkerGuard {
    let appender = tracing_appender::rolling::daily(log_dir, "my-app.log");
    let (file_writer, guard) = tracing_appender::non_blocking(appender);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,my_app=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer())
        .with(fmt::layer().with_ansi(false).with_writer(file_writer))
        .init();

    guard
}
```

`with_ansi(false)` keeps color codes out of the file. `non_blocking` writes from a separate thread, so a slow disk does not stall the UI.

`rolling::daily` adds the date to the name, for example `my-app.log.2026-12-22`, and switches files at midnight UTC. It does not delete old files. Set a limit with the builder:

```rust
let appender = tracing_appender::rolling::Builder::new()
    .rotation(tracing_appender::rolling::Rotation::DAILY)
    .filename_prefix("my-app.log")
    .max_log_files(14)
    .build(log_dir)?;
```

## Keep the guard alive

Dropping `WorkerGuard` flushes the buffer and stops the writer thread. Two mistakes are common:

- `let _ = init_logging(dir);` drops the guard at once, and the file stays empty. Bind it to a name such as `_guard`.
- `std::process::exit` skips destructors, so buffered lines are lost.

GPUI Starter stores the guard in the `LoggingState` global. `logging::shutdown(cx)` drops it from the quit handler, near the end of shutdown, so earlier steps can still log.

## Write structured events

Put values in fields, not in the message. Fields can be filtered and searched:

```rust
tracing::info!(
    target: "my_app::sync",
    account_id,
    items = items.len(),
    "sync finished"
);
tracing::warn!(error = %error, "sync failed");
```

`%` uses `Display` and `?` uses `Debug`. A short, fixed message makes it easy to count how often something happened.

Users share log files, so do not log tokens, file contents or personal data.

## Filter with RUST_LOG

Set levels per module when you run the app:

```sh
RUST_LOG=warn,my_app=debug,my_app::sync=trace cargo run
```

Module names use underscores, even when the package name has hyphens.

GPUI Starter reads `RUST_LOG` and then adds its own directives, including `gpui_starter=trace` and `gpui::window=off`. An added directive replaces one from `RUST_LOG` with the same target. So `RUST_LOG=gpui_starter=warn` has no effect, while a rule for another crate or a more specific target does. Edit `DEFAULT_DIRECTIVES` in `src/services/logging.rs` to change the level for the whole app.

## Use spans in async code

A span groups the events of one operation. In async code, do not hold a guard from `span.enter()` across an `.await`. The task can pause while the span is still entered, and unrelated events then appear inside it.

Attach the span to the future instead:

```rust
use tracing::Instrument as _;

let span = tracing::info_span!("sync", account_id);
runtime.spawn(sync_account(client, account_id).instrument(span));
```

`#[tracing::instrument]` on an `async fn` does the same. It records all arguments by default, so add `skip_all` and list the fields you want.

## Keep tracing out of the panic hook

It is tempting to call `tracing::error!` in a panic hook. A panic can happen while the subscriber or the UI framework holds a lock or a borrow, and logging again can panic or deadlock. A non-blocking writer may also lose the line if the process ends straight away.

The hook in `src/services/lifecycle.rs` uses only the standard library. It writes a JSON report to `crash_reports/` in the data directory, then calls the previous hook. The app reads the report on a later start. See [crash reporting](/docs/crash-reporting/).

## Collect events from the log crate

Many libraries use `log`. With the default `tracing-log` feature of `tracing-subscriber`, `.init()` also installs a bridge that forwards `log` records to your subscriber. If you turn default features off, enable `tracing-log` again to keep it.

Libraries should emit events and never install a subscriber. Only one global subscriber can exist: `init()` panics if there already is one, and `try_init()` returns an error.

## Find the log files

In GPUI Starter, run Open Logs Folder from the [command launcher](/docs/command-launcher/) (Cmd+K on macOS, Ctrl+K on Linux and Windows), or use the button on the [diagnostics page](/docs/diagnostics/). That page also shows whether file logging started and the last logging error.

To send traces to an OpenTelemetry collector, see [telemetry](/docs/telemetry/). It needs the optional `otlp` feature.

## Related pages

- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Crash reporting](/docs/crash-reporting/)
- [Error boundaries](/docs/error-boundaries/)
