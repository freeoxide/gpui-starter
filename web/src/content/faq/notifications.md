---
question: "How do notifications work in a Rust desktop app?"
description: "gpui-starter sends through the native API on macOS and Windows and D-Bus on Linux, then falls back to an in-app toast. An inbox records every attempt."
category: "Features"
order: 14
---

gpui-starter sends notifications through the native API on macOS and Windows, and over D-Bus on Linux. If the native send fails, it tries notify-rust, then shows an in-app toast. Every send is recorded in an inbox that survives restarts. The code is in `src/services/notifications/`, behind the `notifications` feature, which is on by default.

## Which backend gets used

- **macOS:** `UserNotifyBackend` sends through the `user-notify` crate. `NotifyRustBackend` is the fallback.
- **Windows:** `UserNotifyBackend` sends WinRT toasts through `backend/win_toast.rs`, because `user-notify` 0.4 has no button support on Windows. `NotifyRustBackend` is the fallback.
- **Linux:** `NotifyRustBackend` sends over D-Bus. Sandboxed builds (Flatpak, Snap) with the `notifications-portal` feature use the XDG portal first, with `NotifyRustBackend` as the fallback.
- **Browser (wasm):** the Web Notification API.

On macOS, `user-notify` needs a bundle identifier. A plain `cargo run` has none, so sends fall back to notify-rust. Run the app through `scripts/macos-dev-app.sh` to test the native path.

## Permissions

macOS and the browser build ask for permission. Linux and Windows have no permission prompt. The app reads the status at startup. Call `notifications::request_permission_from_window(window, cx)` to show the system prompt. If the user denies it, foreground sends show in-app toasts instead of banners.

The Settings page has a button that opens the system notification settings. It calls `notifications::open_system_settings(cx)`.

## Sending a notification

Build a `NotificationRequest` and call `send_from_window`:

```rust
use crate::notifications::{NotificationRequest, send_from_window};

let request = NotificationRequest::foreground("Export finished", "report.csv saved to ~/Desktop");
send_from_window(request, window, cx);
```

`send_from_window` returns at once. The result is written to the inbox when the send finishes.

- `foreground(title, body)` shows a native banner, and shows an in-app toast if native delivery fails.
- `action_buttons(title, body)` adds Open and Snooze buttons.
- `reply(title, body)` adds a reply field.
- `background_worthy(title, body)` never shows an in-app toast on failure. Use it for update checks and sync status.

## What buttons and replies do on each platform

| Platform | `action_buttons` | `reply` |
|---|---|---|
| macOS, app bundle | Open and Snooze buttons | Reply action with a text field and a Send button |
| macOS, plain `cargo run` | Title and body only | Title and body only |
| Windows | Open and Snooze buttons | Text box with a Send button |
| Linux (D-Bus or portal) | Title and body only | Title and body only |
| Browser | Title and body only | Title and body only |

The buttons are a starting point. When the user clicks one, the app only logs the action ID (`settings.open`, `settings.snooze` or `settings.reply`) and any reply text. Open does not navigate, Snooze does not reschedule, and a reply is not sent anywhere.

To act on a response, edit the handler closures in `UserNotifyBackend::new` in `src/services/notifications/backend/user_notify.rs`. macOS and Windows have separate closures.

Check the snapshot before you offer interactive notifications:

```rust
let snap = crate::notifications::snapshot(cx);
let request = if snap.capabilities.can_send_interactive {
    NotificationRequest::action_buttons("New message", "From: Alice")
} else {
    NotificationRequest::foreground("New message", "From: Alice")
};
send_from_window(request, window, cx);
```

The snapshot also has `permission`, `enabled_by_user`, `degraded_reason` and `last_backend_error` for settings UI.

## The notification inbox

Each send, permission request and settings change adds an item with its title, body, backend, error summary and read state. The inbox keeps at most 200 items and drops the oldest. It is saved to `state.json`.

The inbox page is `src/features/pages/notifications.rs`. It has Mark all read and Clear all buttons.

## Toggling notifications off

The settings toggle sets `native_notifications_enabled`. While it is off, or while macOS permission is denied, no native backend is called, and foreground sends show in-app toasts.

## Common failure modes

- `delivered_natively` means the backend accepted the notification. The OS can still hide the banner, for example under Do Not Disturb or in fullscreen.
- On Windows, toasts from an app ID without a Start Menu shortcut are dropped. The app creates the shortcut at startup and logs a warning if that fails.
- On Linux with no notification daemon, the send fails and `degraded_reason` says so.
- The inbox stores `error_summary`. `degraded` is on the send result and `degraded_reason` is on the snapshot. The inbox has neither.

## Related

- [Notifications reference](/docs/notifications/): backend trait, capabilities, permission table, send flow and initialization.
- [Desktop notifications in Rust](/blog/notifications-rust-desktop-tutorial/): design rationale.
