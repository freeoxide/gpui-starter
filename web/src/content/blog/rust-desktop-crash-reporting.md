---
title: "Crash reporting for Rust desktop apps"
description: "Capture Rust panics in a desktop app with a panic hook, write a report to disk, detect the crash on next launch, upload it, and know when to use minidumps."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, crash, debugging]
draft: false
---

To report crashes from a Rust desktop app, install a panic hook that writes a small JSON file, then read and upload that file on the next launch. This covers Rust panics. Segfaults, stack overflows and aborts in C code never reach the hook and need minidumps.

[gpui-starter](https://github.com/freeoxide/gpui-starter) implements the panic part in `src/services/lifecycle.rs` and `src/services/crash_report.rs`. The [crash reporting docs](/docs/crash-reporting/) describe how to configure it.

## Install a panic hook

```rust
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        handle_panic(&info.to_string(), in_render_path());
        previous(info);
    }));
}
```

Calling `previous` keeps the normal message on stderr. Install the hook as early as you can, because it misses anything before it. The starter does so at the beginning of `app::init`, so a failure while the platform starts is not captured.

The hook observes a panic. It cannot stop one:

- With `panic = "unwind"`, the thread then unwinds. A panic on a spawned thread ends that thread. A panic while GPUI renders ends the process.
- With `panic = "abort"`, the process ends when the hook returns.

## Do little inside the hook

The app is broken when the hook runs. Another thread, or the panicking one, may hold any lock.

- Use blocking `std::fs`, not async code.
- Find the data directory at startup and keep it in a `OnceLock`.
- Do not log through `tracing`; the subscriber may be what panicked. Use `eprintln!`.
- Guard against a panic inside the hook.

```rust
static HANDLING_PANIC: AtomicBool = AtomicBool::new(false);

if HANDLING_PANIC.swap(true, Ordering::SeqCst) {
    return;
}
```

## Choose what to record

The starter's report has these fields:

| Field | Content |
|---|---|
| `id` | Built from the time, process id and a counter |
| `panic_message` | Message and location, up to 2048 bytes |
| `backtrace` | Up to 8192 bytes, empty if not captured |
| `app_version`, `os`, `arch`, `timestamp` | Build and platform |
| `render_path` | Whether the panic happened while rendering a page |
| `recent_errors` | The last 20 errors the app reported, up to 512 bytes each |

Recent errors are often the most useful field, because they show what failed before the panic. Size limits stop one bad message from filling the disk.

Each report is saved as `crash_reports/<id>.json` in the data directory.

## Get a backtrace

`Backtrace::capture()` returns an empty trace unless `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` is set, and users will not set them. The starter uses `capture()`, so its reports normally have no backtrace. In your app, use:

```rust
let backtrace = std::backtrace::Backtrace::force_capture();
```

Avoid setting the variable from `main`. `std::env::set_var` is [unsafe in the 2024 edition](https://doc.rust-lang.org/edition-guide/rust-2024/newly-unsafe-functions.html), because other threads may be reading the environment.

A readable trace also needs symbols. The starter's release profile keeps line tables with `debug = "line-tables-only"` and `strip = "none"`. If you strip the binary, archive the symbols for every release.

## Detect a crash on the next launch

A report file proves there was a panic. A marker file also catches crashes that wrote no report. Create it at startup and delete it on a clean exit. If it exists at the next startup, the last session did not end normally.

```rust
let _ = std::fs::remove_file(&path);
let mut file = std::fs::File::options()
    .write(true)
    .create_new(true)
    .open(&path)?;
write!(file, "pid={pid}\nstarted_at={timestamp}\n")?;
```

Put the marker in the app's data directory. In a shared temporary directory, another user could plant a symlink with that name and make your app overwrite a file.

A marker does not prove a crash. A power cut, a forced shutdown and `kill -9` leave one too.

## Import and upload reports

On the next launch, the starter reads the JSON files into SQLite and deletes each file after its row is saved. Broken files are skipped.

Upload is off unless you set an address at build time:

```bash
GPUI_CRASH_REPORT_URL="https://crashes.example.com/reports" cargo build --release
```

With it, the app sends up to 50 of the newest reports after a crash, when the user presses retry in Diagnostics, and at quit with a five-second limit. A report is marked as uploaded only when the server accepts it. Your server may get the same report twice, so use `id` to remove duplicates.

## Ask before you send

A panic message can contain anything the code formatted into it, and paths include the user's account name. The starter replaces the home directory with `~`, but it cannot recognize other personal data.

The starter also does not ask before uploading or tell the user about the previous crash; it only writes a warning to the log. If you set an upload address, add a dialog that shows the report and asks. The [telemetry post](/blog/rust-desktop-telemetry-privacy/) covers consent.

## When you need minidumps

Use minidumps if your app calls C or C++ code, uses GPU drivers heavily, or disappears without a report. A minidump records thread stacks and registers at the moment of the crash.

- [`crash-handler`](https://github.com/EmbarkStudios/crash-handling) catches the native crash and calls your code.
- [`minidumper`](https://docs.rs/minidumper/latest/minidumper/) lets a separate process write the dump, since the crashed one cannot be trusted.
- [`minidump-writer`](https://github.com/rust-minidump/minidump-writer) writes the file.

You also have to ship the helper process, keep symbols for every build and process dumps on a server. Dumps contain raw stack memory, so treat them as sensitive. The starter does not include any of this.

## Test the pipeline

Unit tests can check that a report survives a write and a read, that broken JSON is skipped and that long fields are cut. The starter's are in `src/services/crash_report.test.rs`.

Then test a packaged release build by hand: add a hidden command that panics, run it, check the file, start the app again, and confirm the report was imported and sent.

For errors that should not crash the app, see [error handling in Rust GUI apps](/blog/rust-desktop-error-boundaries/).
