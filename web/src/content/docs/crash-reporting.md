---
title: "Crash reporting for Rust desktop apps with GPUI"
label: Crash reporting
description: "How gpui-starter writes a JSON report for each Rust panic, stores it in SQLite, and uploads it to your endpoint the next time the app starts."
---

A Rust panic prints a backtrace to stderr and exits. That output is lost once the terminal closes. The crash reporting module in gpui-starter writes a JSON report for each panic, stores it in SQLite, and uploads it to an endpoint you configure. Reports from a crash upload on the next launch.

For the startup and shutdown order, see [Architecture](/docs/architecture/).

## How it works

1. **Panic hook.** Installed at startup. It writes the report to disk, then calls the previous hook.
2. **Crash marker.** A file written at startup and removed at quit. If it still exists on the next launch, the previous run did not quit normally.
3. **Upload pipeline.** After a crash, moves pending reports from disk into SQLite and POSTs them to the endpoint.

## Module structure

```tree
src/services/crash_report.rs                # CrashReport model, file I/O, upload logic
src/services/storage/backend.rs             # SQLite reads and writes for crash reports
src/persistence/sqlite/db_migrations.rs     # crash_reports table (migration 3)
src/app/init.rs                             # Startup and shutdown wiring
src/services/lifecycle.rs                   # Panic hook, crash marker, render-path tracking
src/features/pages/diagnostics/mod.rs       # Diagnostics page (crash report status)
src/features/pages/error_playground/mod.rs  # Page with a background panic button
```

## CrashReport data model

Every panic produces a `CrashReport`:

```rust
pub struct CrashReport {
    pub id: String,                 // crash-<nanos in hex>-<pid>-<sequence>
    pub panic_message: String,      // Panic info string, at most 2048 characters
    pub backtrace: String,          // At most 8192 characters, empty unless RUST_BACKTRACE or RUST_LIB_BACKTRACE is set
    pub app_version: String,        // CARGO_PKG_VERSION at compile time
    pub os: String,                 // std::env::consts::OS
    pub arch: String,               // std::env::consts::ARCH
    pub timestamp: String,          // RFC 3339, UTC
    pub render_path: bool,          // Whether the render guard was active (see Error boundary)
    pub recent_errors: Vec<String>, // Up to 20 messages, each at most 512 characters
}
```

Paths under the home directory are replaced with `~` in the panic message, the backtrace, and the recent errors.

`recent_errors` is filled by `lifecycle::track_recent_error`, which the error surface, reload, and restart code call.

## Panic hook

`app::init` in `src/app/init.rs` installs the hook early in startup, before the crash marker is written. The hook wraps the previous hook and then:

- Stores the panic summary for the error boundary.
- Sets the render-panic flag if the render guard was active.
- Writes the report to `{data_dir}/crash_reports/{id}.json` with `std::fs`. The hook uses only std and static state, because GPUI or tracing may be mid-borrow when a panic fires. A panic inside the hook writes nothing.

Panics before `set_app_data_dir` runs write no file. That call happens after `app_state` initializes.

The backtrace is captured only when `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` is set. Otherwise the field is empty.

## Crash marker

The marker is a file named `crash-marker` in the app data directory. It is not written to the temp directory. On Unix it is created with mode `0600`.

```ini
pid=12345
started_at=2026-06-05T14:30:00.000000000+00:00
```

At startup, `check_previous_crash` reads the old marker and logs it. `write_crash_marker` then replaces it. Quit removes the marker. If the process is killed or exits without quitting normally, the marker stays and the next launch sees it.

## File-based persistence

Reports are written as JSON to `{data_dir}/crash_reports/`. On the next launch, builds with `storage-sqlite` read the directory, sort the reports newest first, and save each one to SQLite. A file is deleted only after its row is saved. Files that fail to parse are logged and kept.

## SQLite persistence

Migration 3 creates the `crash_reports` table. The `uploaded` column is `0` until an upload succeeds.

```sql
CREATE TABLE IF NOT EXISTS crash_reports (
    id TEXT PRIMARY KEY,
    panic_message TEXT NOT NULL,
    backtrace TEXT NOT NULL,
    app_version TEXT NOT NULL,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    render_path BOOLEAN NOT NULL DEFAULT 0,
    recent_errors TEXT NOT NULL DEFAULT "[]",  -- JSON array
    uploaded BOOLEAN NOT NULL DEFAULT 0,
    uploaded_at TEXT,
    upload_error TEXT                          -- not written by the current code
);

CREATE INDEX IF NOT EXISTS idx_crash_reports_timestamp ON crash_reports (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_crash_reports_uploaded ON crash_reports (uploaded);
```

Storage maintenance deletes a report 30 days after it is uploaded (`CRASH_REPORT_RETENTION_DAYS` in `src/services/storage/backend.rs`).

## Upload pipeline

The endpoint is read from a compile-time variable. The URL is baked into the binary. If the variable is unset, uploads are disabled.

```bash
GPUI_CRASH_REPORT_URL=https://api.example.com/crash-reports cargo build --release
```

A run does the following:

1. Moves pending files into SQLite, then loads up to 50 rows with `uploaded = 0`, newest first. Rows past 50 wait for a later run.
2. POSTs each report as JSON with `Content-Type: application/json`, one at a time.
3. On a 2xx response, sets `uploaded = 1` and `uploaded_at`. Any other status or a transport error leaves the row pending and sets `last_upload_error`.
4. Updates the `CrashReportSnapshot` global. `pending_count` never exceeds 50, the size of one batch.

A run starts on the launch after a crash, from **Retry Crash Upload** on the Diagnostics page, from `crash_report::upload_pending_reports(cx)`, and at quit. A run does nothing if the endpoint is empty or another run is in progress. With no endpoint, reports stay in SQLite.

```rust
pub struct CrashReportSnapshot {
    pub pending_count: usize,
    pub last_crash_timestamp: Option<String>,
    pub upload_endpoint: String,
    pub last_upload_error: Option<String>,
    pub upload_in_progress: bool,
}
```

Read it from any GPUI context:

```rust
let snap = crash_report::snapshot(cx);
println!("pending: {}, last crash: {:?}", snap.pending_count, snap.last_crash_timestamp);
```

## Error boundary

A render panic ends the process, and nothing in the starter catches it. The report on disk is what remains.

`render_path` is `true` only while `enter_render_path()` is active, which covers the `active_page_view` call in `src/shell/root/app_root/render.rs`. GPUI calls the page's own `render` later, during layout, so a panic there is reported with `render_path: false`. For the fallback page, see [Error boundaries](/docs/error-boundaries/).

## Configuration

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `GPUI_CRASH_REPORT_URL` | compile-time env | `""` | Upload endpoint. Empty disables uploads. |
| `data_dir` | runtime path | from `app_state::paths` | Holds `crash_reports/` and `crash-marker`. |
| `recent_errors` | in-memory ring buffer | 20 entries | Error messages attached to reports. |

Persistence and upload need the `storage-sqlite` feature. The `standard` feature set, which is the default, enables it. Builds without it, such as `--no-default-features`, still write report files and the crash marker, but nothing reads the files back or uploads them. Wasm builds have no crash marker and do not upload reports.

## Initialization and shutdown

At startup, `src/app/init.rs` installs the panic hook, sets the data directory, checks for the previous marker, and writes a new marker. `crash_report::initialize` then sets the `CrashReportSnapshot` global. Ingest and upload start once the storage runtime exists. An upload runs only if the previous run crashed.

On quit, `crash_report::shutdown` starts a final upload and waits up to 5 seconds for an upload that is already running. The crash marker is removed during quit.

## Diagnostics page

The [Diagnostics](/docs/diagnostics/) page reads `CrashReportSnapshot` and shows the pending count, the last crash timestamp, the upload endpoint, and the last upload error. **Retry Crash Upload** starts a run. **Trigger Test Panic** triggers a test panic and appears only in debug builds.

## Related

- [Architecture](/docs/architecture/): app structure and startup order
- [Diagnostics](/docs/diagnostics/)
- [Error boundaries](/docs/error-boundaries/)
- [Testing](/docs/testing/)
- [Notifications](/docs/notifications/)
- [Crash reporting in Rust desktop apps](/blog/rust-desktop-crash-reporting/)
- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Rust desktop error boundaries](/blog/rust-desktop-error-boundaries/)
