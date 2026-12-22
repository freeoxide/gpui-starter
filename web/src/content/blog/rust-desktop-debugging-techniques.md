---
title: "Debugging Rust desktop apps: logs, panics, diagnostics"
description: "How to debug a Rust desktop app on machines you cannot access: rolling log files with tracing, a panic hook that saves reports, and copyable diagnostics."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, debugging, techniques]
draft: false
---

When a desktop app fails on a user's machine, all you have is what the app wrote down. Set up three things before you ship: log files that outlive the process, a panic hook that saves a report, and a way for the user to send you both. The code here uses `tracing` and the standard library, and works with any Rust GUI framework.

## Write logs to a file

Users who start an app from the Dock or Start menu never see stdout. Use `tracing` with `tracing-appender` to write a daily file:

```rust
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, prelude::*};

fn init_logging(log_dir: &std::path::Path) -> WorkerGuard {
    let appender = tracing_appender::rolling::daily(log_dir, "myapp.log");
    let (writer, guard) = tracing_appender::non_blocking(appender);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,myapp::render=warn,myapp::db=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::fmt::layer().with_ansi(false).with_writer(writer))
        .init();

    guard
}
```

Keep the [`WorkerGuard`](https://docs.rs/tracing-appender/latest/tracing_appender/non_blocking/struct.WorkerGuard.html) alive until the app exits. Dropping it flushes the buffer, so a guard dropped at the end of setup loses later messages, and `std::process::exit` can lose the last ones.

The filter falls back to per-module levels, and `RUST_LOG` overrides them.

Use fields instead of building strings, so you can search for a value later:

```rust
tracing::error!(
    target: "myapp::db",
    path = %db_path.display(),
    error = %err,
    elapsed_ms = elapsed.as_millis() as u64,
    "database migration failed"
);
```

[Structured logging with tracing](/blog/integrating-tracing-rust-logging/) covers setup in more depth. Do not log tokens, file contents or personal data: these files will be sent to you.

## Save a report when the app panics

The default panic message goes to stderr, which the user does not see. A hook can save it:

```rust
use std::{backtrace::Backtrace, fs, path::PathBuf};

pub fn install_panic_hook(report_dir: PathBuf) {
    let previous = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        let time = chrono::Utc::now().format("%Y%m%dT%H%M%S%.3f");
        let report = format!(
            "version: {}\nos: {} {}\n{info}\n\n{}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            Backtrace::force_capture(),
        );
        let _ = fs::create_dir_all(&report_dir);
        let _ = fs::write(report_dir.join(format!("crash-{time}.txt")), report);
        previous(info);
    }));
}
```

- **Use `force_capture`.** `Backtrace::capture()` [does nothing](https://doc.rust-lang.org/std/backtrace/struct.Backtrace.html) unless `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` is set, and on a user's machine neither is.
- **Keep symbols.** Cargo's release profile has `debug = false` by default. `debug = "line-tables-only"` adds file and line numbers.
- **The hook does not catch the panic.** It runs [before the panic runtime](https://doc.rust-lang.org/std/panic/fn.set_hook.html), with both `unwind` and `abort`. Unwinding then continues.
- **Avoid locks and your logger inside the hook.** The code that panicked may be holding them.

[Crash reporting for Rust desktop apps](/blog/rust-desktop-crash-reporting/) covers uploading reports.

## Detect crashes that never panic

A segfault, a stack overflow or a kill by the OS skips the hook. Write a marker file at startup and delete it as the last step of a clean quit. If it is there on the next launch, the previous run ended abnormally. [Lifecycle management](/blog/rust-desktop-lifecycle-management/) shows the code.

## Give users one button for diagnostics

Asking for logs, OS version and app version separately takes several messages. Collect them in the app:

```rust
pub fn diagnostics_text(log_path: &std::path::Path) -> String {
    let log = std::fs::read_to_string(log_path).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    let recent = lines[lines.len().saturating_sub(200)..].join("\n");

    format!(
        "version: {}\nos: {} {}\n\nrecent log:\n{recent}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}
```

Copy it to the clipboard or save it to a file, and let the user read it before sending. Replace the home directory with `~`, since paths often contain a real name.

## Upload only with consent

Automatic crash uploads tell you about failures nobody reports. Ask first, show what is sent, and keep a setting to turn it off. Send on the next launch and not from the panic hook, where the process may be in a bad state. See [telemetry and privacy](/blog/rust-desktop-telemetry-privacy/).

## Find slow frames

To catch occasional stutter, time the suspect operation and log only when it is slow:

```rust
let started = std::time::Instant::now();
let rows = self.filter_rows(&query);
let elapsed = started.elapsed();
if elapsed > std::time::Duration::from_millis(4) {
    tracing::warn!(elapsed_us = elapsed.as_micros() as u64, rows = rows.len(), "slow filter");
}
```

For anything beyond that, use a profiler: [how to profile a Rust desktop app](/blog/rust-desktop-performance-profiling/).

## Keep debug tools out of release builds

Use `#[cfg(debug_assertions)]` for tools only developers need, and a Cargo feature for tools that some release builds include:

```rust
#[cfg(debug_assertions)]
fn trigger_test_panic() {
    panic!("test panic");
}

#[cfg(feature = "diagnostics")]
pub mod diagnostics;
```

A test panic is worth having, because it proves the reporting path works before a real crash does.

## What gpui-starter includes

- `src/services/logging.rs`: console output and a daily `gpui-starter.log` in the app's data directory
- `src/services/lifecycle.rs`: the panic hook and crash marker
- `src/services/crash_report.rs`: JSON reports with recent errors, and upload only when built with `GPUI_CRASH_REPORT_URL`
- `src/features/pages/diagnostics/`: a page that copies diagnostics to the clipboard and opens the log folder

Its hook uses `Backtrace::capture()`, so set `RUST_BACKTRACE=1` to get a backtrace in its reports. See the [diagnostics](/docs/diagnostics/) and [crash reporting](/docs/crash-reporting/) docs.
