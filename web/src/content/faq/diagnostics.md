---
question: "How do I debug or view the internal state of a GPUI app?"
description: "Open the Diagnostics page from the sidebar or the command launcher. It shows live state for each subsystem and has buttons to copy a summary or open logs."
category: "Advanced"
order: 17
---

Open the Diagnostics page from the sidebar (info icon), or search for "Diagnostics" in the command launcher. It shows a key/value table read from each subsystem. No setup is needed.

The page needs the `diagnostics` feature. That feature is in `standard` (the default) and `full`. Builds with `--no-default-features` leave the page out.

## When to use it

- **Crashes:** lifecycle stage, last panic summary, pending crash reports, last upload error.
- **Failed storage migration:** schema version, last migration result, last storage error.
- **Telemetry not sending:** compiled, consented, enabled, mode, last error.
- **Notifications not showing:** permission state and degraded reason.

## Buttons

- **Refresh** has no effect in the current code: it sends an event that the app root ignores. Rows update when one of the globals the page observes changes.
- **Copy Diagnostics** copies one line: app name, version, active route, lifecycle stage and connectivity state. The full table is not copied.
- **Open Logs Folder** opens the log directory in the system file manager.
- **Reset First-Run** sets `first_run_completed` to false. The setup panel shows again.
- **Dismiss Latest Error** removes the newest entry from the error surface.
- **Retry Crash Upload** resends pending crash reports to the configured endpoint.
- **Trigger Test Panic** appears only in debug builds. It panics on purpose so you can test crash reporting.

## Limits

Connectivity, session, secure storage, logging and command rows are not tied to a global the page observes. They update only when the page re-renders for another reason.

## More

[Diagnostics](/docs/diagnostics/) lists every row, the buttons' behavior, and how to add a row. [Crash reporting](/docs/crash-reporting/) covers the crash report rows.
