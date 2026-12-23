---
title: "Diagnostics page: inspect GPUI app state"
label: Diagnostics
description: "The gpui-starter diagnostics page lists storage, connectivity, auth, crash report and capability state, and copies a summary for bug reports."
---

The diagnostics page (`src/features/pages/diagnostics/mod.rs`) shows key/value rows read from subsystem snapshots. It also has buttons for recovery actions. Reset First-Run and the crash upload button change app state, so the page is not read-only.

Use it to see the state of the whole app in one place when you debug a problem or write a bug report.

For the architecture behind it, see [Architecture](/docs/architecture/). For the debugging workflow, see [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/).

## Module location

The page is a GPUI view in `src/features/pages/diagnostics/`. `mod.rs` holds the view and its buttons. `rows.rs` builds the rows.

The page needs the `diagnostics` feature. It is in the default `standard` and `full` sets, and not in `minimal`. In a custom feature set, also enable `auth-core`, `notifications` and `storage-sqlite`, which `modules.toml` lists as required. The route is `gpui-starter://diagnostics`. See [Routing](/docs/routing/).

## What the page displays

`rows::build_diagnostic_rows` reads one snapshot per subsystem:

| Category | Source | Example rows |
|----------|--------|--------------|
| App metadata | Compile-time env vars | App name, version |
| Lifecycle | `LifecycleState` | Stage (Starting/Running/ShuttingDown/Crashed), startup step, shutdown step, startup error, panic summary |
| Notifications | `notifications::snapshot()` | Active backend, permission state, degraded reason |
| Connectivity | `connectivity::snapshot()` | State, probe URL, last error |
| Secure storage | `secure_storage::snapshot()` | Available, last error |
| Session and auth | `session::snapshot()`, `auth_ui::snapshot()` | Session state, auth state, provider, token expiry, store backend, first-run pending |
| Commands | `commands::REGISTRY` | Count, titles, enabled state and disabled reason per command |
| Logging | `logging::snapshot()` | Enabled, guard active, last error |
| Storage | `storage::snapshot()` | Available, healthy, DB path, schema version, last maintenance, last migration, error |
| Telemetry | `telemetry::snapshot()` | Compiled, consented, enabled, mode, endpoint, error, events recorded |
| Accessibility | `accessibility::snapshot()` | AccessKit linked, bridge enabled, status |
| Desktop actions | `desktop_actions::snapshot()` | Clipboard, picker, and opener availability, active watchers, last error |
| Undo/redo | `undo_stack::snapshot()` | Stack sizes, last label, last timestamp, last rejected |
| Shortcuts | `shortcuts::snapshot()` | Enabled, registered, accelerator, error |
| Error surface | `error_surface::latest()`, `record_count()` | Count, latest message |
| Crash reports | `crash_report::snapshot()` | Pending count, last timestamp, upload endpoint, last upload error |
| App paths | `app_state` (only when config is loaded) | Config, data, cache, and log directories, log file prefix, state file, active route, config version, load and save errors |
| Capabilities | `capabilities::snapshot()` | One row per registered capability |

### Capability rows

Each subsystem registers its status with `capabilities::set()` at startup. The page renders one row per entry:

```text
Capability:native_notifications: supported=true enabled=true degraded=false reason=- error=-
```

`reason` and `error` show `-` when unset. See [Architecture](/docs/architecture/) for the capability system.

## Action buttons

| Button | Behavior |
|--------|----------|
| Refresh | Pushes `DiagnosticsChanged` onto the app event queue. The app root's handler for that event does nothing, so the button does not re-read the snapshots. |
| Reset First-Run | Sets `first_run_completed` to false in the app config. |
| Copy Diagnostics | Calls `desktop_actions::copy_diagnostics(cx)`. On failure, reports to the error surface. |
| Open Logs Folder | Calls `desktop_actions::open_logs_folder(cx)`, which opens the log directory in the system file manager. On failure, reports to the error surface. |
| Dismiss Latest Error | Dismisses the newest entry from `error_surface::latest()`. |
| Retry Crash Upload | Calls `crash_report::upload_pending_reports(cx)`. |

A seventh button, Trigger Test Panic, appears only in debug builds (`cfg!(debug_assertions)`). It panics on purpose so you can check crash report generation end to end.

## How it works

### Re-rendering

`DiagnosticsPage::new` subscribes to 13 globals through a `track` helper in `mod.rs`:

```rust
fn track<T: Global>(window: &mut Window, cx: &mut Context<DiagnosticsPage>) -> Subscription {
    cx.observe_global_in::<T>(window, |_, _, cx| cx.notify())
}
```

A change to one of these globals re-renders the page. Session, connectivity, logging, and command state are not among them, so their rows update only on the next re-render. The subscriptions live in `_subscriptions`, and dropping the page drops them.

### Clipboard export

`desktop_actions::copy_diagnostics(cx)` calls `build_diagnostics_text` in `src/services/desktop_actions.rs`. It returns one line for pasting into a bug report:

```rust
fn build_diagnostics_text(cx: &App) -> String {
    let app_state = crate::app_state::config(cx);
    let stage = cx
        .try_global::<crate::lifecycle::LifecycleState>()
        .map(|s| s.stage)
        .unwrap_or(crate::lifecycle::LifecycleStage::Starting);
    let connectivity = crate::connectivity::snapshot(cx);
    format!(
        "app={} version={} route={} lifecycle={:?} connectivity={:?}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        app_state.active_route.to_url(),
        stage,
        connectivity.state
    )
}
```

## Accessing the page

Open `gpui-starter://diagnostics`, pick Diagnostics in the sidebar, or search for "Diagnostics" in the [command launcher](/docs/command-launcher/) (`Cmd+K` on macOS, `Ctrl+K` on Linux and Windows).

These commands run from the command launcher without opening the page:

| Command | Effect |
|---------|--------|
| Copy Diagnostics | Clipboard export from any context |
| Open Logs Folder | Reveal logs in system file manager |
| Open Config Folder | Reveal config directory in system file manager |

## Adding custom rows

1. Create a snapshot struct for your subsystem and install it as a GPUI global. Add a `snapshot(cx: &App)` function that reads it.
2. In `DiagnosticsPage::new` in `mod.rs`, add `track::<MySnapshot>(window, cx)` to the `vec![]`.
3. In `build_diagnostic_rows` in `rows.rs`, push a row with a locale key as its label:

```rust
let my = my_subsystem::snapshot(cx);
rows.push(row("diagnostics_my_status", &my.status));
```

Then add `diagnostics_my_status` to `locales/en.yml` and `locales/zh-CN.yml`. `row()` localizes the key before it renders the label.

## Extending the clipboard export

Edit `build_diagnostics_text` in `src/services/desktop_actions.rs` to add fields. Keep the output on one line. The full set of rows stays on the page.

## Related docs

- [Architecture](/docs/architecture/): how globals, capabilities, and the event bus fit together
- [Notifications](/docs/notifications/): the notification state shown here
- [Secure Storage](/docs/secure-storage/): the credential storage row
- [Routing](/docs/routing/): how pages map to URLs
- [Testing](/docs/testing/): installing and removing globals in page tests

## Related blog posts

- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Rust desktop crash reporting](/blog/rust-desktop-crash-reporting/)
- [Rust desktop error boundaries](/blog/rust-desktop-error-boundaries/)
