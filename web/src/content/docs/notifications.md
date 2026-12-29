---
title: "Desktop notifications in Rust with GPUI"
label: Notifications
description: "Send native notifications from a GPUI app on macOS, Windows, Linux and the web, with fallback backends, action buttons, replies and a saved inbox."
---

The notification module (`src/services/notifications/`) sends desktop notifications through native OS APIs. If the primary backend fails, it tries the secondary backend. If both fail, the send result is marked degraded, and a `ForegroundOnly` request shows an in-app toast. Every send attempt is recorded in a persistent inbox.

The module is behind the `notifications` Cargo feature, which `standard` and `full` enable. The `notifications-portal` feature adds an XDG portal backend for sandboxed Linux builds such as Flatpak and Snap.

For the design background, see the [notifications blog post](/blog/notifications-rust-desktop-tutorial/).

## Module structure

```tree
src/services/notifications/
├── mod.rs                 # Public API re-exports
├── inbox.rs               # Persistent inbox store (NotificationInboxState)
├── service/
│   ├── api.rs             # initialize, send_from_window, permission and settings functions
│   ├── backend_service.rs # NotificationService, runtime snapshot, fallback chain
│   ├── mod.rs             # Service re-exports
│   └── types.rs           # Request, capability, permission and result types
└── backend/
    ├── mod.rs             # NotificationBackend trait
    ├── user_notify.rs     # Primary backend on macOS and Windows
    ├── win_toast.rs       # Windows toast XML, called by user_notify.rs
    ├── notify_rust.rs     # Secondary backend on native targets
    ├── portal.rs          # XDG portal backend (notifications-portal feature, sandboxed Linux)
    └── web.rs             # Browser backend (wasm)
```

The inbox page is `src/features/pages/notifications.rs`.

## NotificationBackend trait

Every backend implements this trait:

```rust
#[async_trait]
pub trait NotificationBackend: Send + Sync {
    fn kind(&self) -> NotificationBackendKind;
    fn capabilities(&self) -> NotificationCapabilities;
    async fn refresh_permission_state(&self) -> NotificationPermissionState;
    async fn request_permission(&self) -> NotificationPermissionState;
    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()>;
}
```

`NotificationService` holds two slots. `primary` is an `Option<Arc<dyn NotificationBackend>>` because a platform may have no primary backend. `secondary` is always set: `NotifyRustBackend` on native targets and a stub on wasm. On send, the service tries the primary, then the secondary. If both fail, the result has backend `UiOnly` and `degraded: true`.

## Backend selection

| Backend | Crate | When used | Interactive | Permission API |
|---------|-------|-----------|-------------|----------------|
| `UserNotifyBackend` | `user-notify` on macOS, `windows` on Windows | Primary on macOS and Windows | Yes | macOS only |
| `NotifyRustBackend` | `notify-rust` | Primary on non-sandboxed Linux. Secondary on every native platform. | No | No |
| `PortalBackend` | `ashpd` | Primary on sandboxed Linux with `notifications-portal` | No | No |
| `WebNotificationBackend` | `web-sys` | Primary on wasm builds | No | Yes |
| In-app toast | `gpui-kit` | Fallback when native delivery fails (`ForegroundOnly` requests) | No | No |

`NotificationService::new()` selects the primary at startup:

- macOS and Windows: `UserNotifyBackend::new()`. On macOS it fails without a bundle identifier or when the notification categories cannot be registered.
- Linux: `PortalBackend` when the app runs sandboxed and `notifications-portal` is enabled. Otherwise there is no primary.
- wasm: `WebNotificationBackend`.

If the primary cannot be created, its slot stays `None`, the error is logged, and the error is stored in `last_backend_error`.

### Backend capabilities

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NotificationCapabilities {
    pub can_request_permission: bool,
    pub can_read_permission_state: bool,
    pub can_send_immediate_native: bool,
    pub can_send_interactive: bool,
    pub requires_packaged_runtime: bool,
}
```

| Capability | UserNotify (macOS) | UserNotify (Windows) | NotifyRust (Linux) | NotifyRust (Windows) |
|------------|--------------------|----------------------|--------------------|----------------------|
| `can_request_permission` | Yes | No | No | No |
| `can_read_permission_state` | Yes | No | No | No |
| `can_send_immediate_native` | Yes | Yes | Yes | Yes |
| `can_send_interactive` | Yes | Yes | No | No |
| `requires_packaged_runtime` | Yes | No | No | Yes |

`PortalBackend` reports the NotifyRust (Linux) values, except `requires_packaged_runtime` is Yes.

The snapshot reports the capabilities of the active backend, which is the primary when one exists. Use `snapshot(cx).capabilities` to show or hide UI such as a "Request Permission" button.

### What works on each platform

This table covers the primary path on each platform, which is `NotifyRustBackend` on Linux outside a sandbox.

| Feature | macOS (bundled app) | Windows | Linux | Linux portal | Web |
|---------|---------------------|---------|-------|--------------|-----|
| Open and Snooze buttons | Yes | Yes | No | No | No |
| Reply text field | Yes | Yes | No | No | No |
| `play_sound` | No effect | Yes | Yes | No effect | `false` makes the notification silent |
| `thread_id` | Groups notifications | A repeated ID replaces the earlier toast | Not used | Not used | Notification tag |

- **macOS:** `user_notify.rs` registers the action and reply categories with the system through the `user-notify` crate.
- **Windows:** `win_toast.rs` writes the buttons and the reply field into the XML of each toast. The `user-notify` crate is not a dependency on Windows.
- **Fallback:** `NotifyRustBackend` ignores the category on every platform, so a send that falls back to it has no buttons.

Clicking a button or sending a reply does not change anything in the app yet. The response handlers only log `native notification response` with the action ID (`settings.open`, `settings.snooze` or `settings.reply`) and any reply text. To act on a response, extend the handler that `UserNotifyBackend::new()` installs in `backend/user_notify.rs`.

On Windows, `src/platform/toast_identity.rs` sets the app ID `com.gpui-starter.app` and creates a Start Menu shortcut at startup. If that fails, the app logs a warning and continues.

## Permission handling

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationPermissionState {
    Unknown,
    Unsupported,
    Unavailable(String),
    NotDetermined,
    Denied,
    Authorized,
}
```

| Platform | Backend | Permission state |
|----------|---------|------------------|
| macOS, bundled app | `UserNotifyBackend` | Reads the `UNUserNotificationCenter` settings. Maps them to `Authorized`, `Denied` or `NotDetermined`, and any other status to `Unavailable`. Requests access with `first_time_ask_for_notification_permission`. |
| macOS, no bundle identifier | `NotifyRustBackend` | `Unavailable`, with the primary backend's error. |
| Windows | `UserNotifyBackend` | `Unsupported` |
| Linux | `NotifyRustBackend` or `PortalBackend` | `Unsupported`. No permission model. |

On macOS, the bundle identifier comes from the bundled app. Launch the app through `scripts/macos-dev-app.sh`, not `cargo run`.

To request permission from a window:

```rust
notifications::request_permission_from_window(window, cx);
```

On macOS the first call shows the system permission dialog. The result is stored in the snapshot, recorded in the inbox, and shown as an in-app message.

To open the system notification settings:

```rust
notifications::open_system_settings(cx);
```

On macOS this opens `x-apple.systempreferences:com.apple.Notifications-Settings.extension`. On Linux it runs `gnome-control-center notifications`, and falls back to `xdg-open settings://notifications`. On Windows it opens `ms-settings:notifications`. If the command fails, the error is stored in `last_backend_error`. On other platforms the function sets `last_backend_error` without trying to open anything.

## Notification inbox

Send attempts, permission requests and settings toggles are recorded in the inbox. Some updater events are recorded too. The inbox is held in the `NotificationInboxState` GPUI global and saved to `state.json` in the app config directory. Saves go through the config store's debounced write.

### Inbox item

```rust
pub struct NotificationInboxItem {
    pub id: NotificationId,
    pub created_at: AppTimestamp,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub backend: String,           // "user-notify", "notify-rust", "xdg-portal", "web-notification", "in-app only"
    pub error_summary: Option<String>,
}
```

The item does not store `delivered_natively` or `degraded`. Read those from the send result.

### Inbox operations

| Function | Description |
|----------|-------------|
| `inbox::initialize(cx)` | Load the saved inbox and install the global. The app calls it before `notifications::initialize`. |
| `inbox::with_items(cx, f)` | Run `f` on the items without cloning them. |
| `inbox::unread_count(cx)` | Count unread items. |
| `inbox::record(item, cx)` | Insert an item at the front and save. |
| `inbox::mark_all_read(cx)` | Mark every item as read and save. |
| `inbox::clear_all(cx)` | Remove all items and save. |

The inbox holds at most 200 items (`MAX_INBOX_ITEMS`). Items past that limit are dropped from the end on every change.

### Sidebar integration

`src/features/pages/notifications.rs` renders the inbox. It observes `NotificationInboxState` and shows the unread count, and for each item its timestamp, backend, read state and error if any. It has Mark all read and Clear all buttons. The status bar shows the unread count too. To register a page in the sidebar, see the [routing guide](/docs/routing/).

## Sending a notification

Build a `NotificationRequest` and call `send_from_window`:

```rust
use crate::notifications::{NotificationRequest, send_from_window};

let request = NotificationRequest::foreground("Download complete", "save.zip is ready");
send_from_window(request, window, cx);
```

`send_from_window` spawns the send and returns at once. The result is applied to the snapshot and recorded in the inbox when the send finishes.

### Request builders

| Method | Use case |
|--------|----------|
| `foreground(title, body)` | `ForegroundOnly` importance. Asks for a sound. |
| `action_buttons(title, body)` | Sets the action category with Open and Snooze buttons. Shown on macOS and Windows. |
| `reply(title, body)` | Sets the reply category with a text field. Shown on macOS and Windows. |
| `background_worthy(title, body)` | `BackgroundWorthy` importance. No in-app toast on native failure. |
| `test_notification(title, body)` | `BackgroundWorthy` importance, and always shows an in-app message. |

### Request fields

```rust
pub struct NotificationRequest {
    pub title: SharedString,
    pub body: SharedString,
    pub play_sound: bool,          // default: true; no effect on macOS
    pub thread_id: Option<String>, // see the platform table above
    pub category: Option<String>,  // maps to interactive action sets
    pub prefer_native: bool,       // default: true; false skips native delivery
    pub importance: NotificationImportance,
    pub force_in_app_feedback: bool, // show an in-app message even when native delivery succeeds
}
```

### Importance levels

| Level | Behavior |
|-------|----------|
| `ForegroundOnly` | If native delivery fails, an in-app toast appears via `window.push_notification`. |
| `BackgroundWorthy` | No in-app toast on native failure. Use it for update checks, sync status and other background events. On Linux it is sent with critical urgency, which passes Do Not Disturb. |

### Send flow

1. `send_from_window` reads `enabled_by_user` and the permission state. Sending is off when the user has disabled it or the permission is `Denied`.
2. When sending is off, or `prefer_native` is `false`, `send` returns a `UiOnly` result without calling a backend. The in-app toast and the inbox entry still happen.
3. Otherwise the primary backend is tried.
4. If the primary fails or does not exist, the secondary backend is tried.
5. An inbox item records the backend used and any error summary.
6. An in-app toast appears when `force_in_app_feedback` is set, or when native delivery failed and importance is `ForegroundOnly`.

Each backend call has a 15-second deadline. A timeout or a panic counts as a failure. `delivered_natively` means the backend accepted the notification. The OS can still hide the banner, for example under Do Not Disturb, so it does not confirm that the user saw it.

### Send result

```rust
pub struct NotificationSendResult {
    pub backend_used: NotificationBackendKind,
    pub degraded: bool,
    pub delivered_natively: bool,
    pub error_summary: Option<SharedString>,
    pub importance: NotificationImportance,
}
```

`degraded` is `true` when a primary backend failed and the secondary delivered, when every backend failed, or when a `BackgroundWorthy` request was skipped without a native attempt. The snapshot's `degraded_reason` holds the message for settings UI.

## Initialization

Call the two initializers during app startup. `src/app/init.rs` does this behind the `notifications` feature, inbox first:

```rust
notifications::inbox::initialize(cx);
notifications::initialize(cx);
```

`notifications::initialize` does four things:

1. Creates the `NotificationService` and selects the backends.
2. Builds the `NotificationRuntimeSnapshot` and installs `NativeNotificationState` as a GPUI global.
3. Publishes the `native_notifications` capability.
4. Starts an async permission refresh. On Linux it also probes the notification daemon over D-Bus. If no daemon owns `org.freedesktop.Notifications`, `degraded_reason` says so.

### Runtime snapshot

```rust
pub fn snapshot(cx: &App) -> NotificationRuntimeSnapshot {
    cx.global::<NativeNotificationState>().snapshot.clone()
}
```

The snapshot has these fields: `enabled_by_user`, `permission`, `active_backend`, `capabilities`, `last_backend_error`, `degraded_reason`, `daemon_present` and `daemon_capabilities`. Use them to drive status UI in settings pages.

## Toggling notifications at runtime

```rust
// Disable native notifications
notifications::set_native_notifications_enabled(false, cx);

// Re-enable
notifications::set_native_notifications_enabled(true, cx);
```

This saves the `native_notifications_enabled` setting, updates the snapshot and the capability, and records a settings entry in the inbox.

## Adding a custom backend

Add a backend for a platform or service that the built-in backends do not cover.

### Step 1: Create the backend file

Create `src/services/notifications/backend/my_backend.rs`:

```rust
use async_trait::async_trait;
use super::NotificationBackend;
use crate::notifications::{
    NotificationBackendKind, NotificationCapabilities,
    NotificationPermissionState, NotificationRequest,
};

pub struct MyBackend;

#[async_trait]
impl NotificationBackend for MyBackend {
    fn kind(&self) -> NotificationBackendKind {
        NotificationBackendKind::UiOnly // or add a new variant to the enum
    }

    fn capabilities(&self) -> NotificationCapabilities {
        NotificationCapabilities {
            can_request_permission: false,
            can_read_permission_state: false,
            can_send_immediate_native: true,
            can_send_interactive: false,
            requires_packaged_runtime: false,
        }
    }

    async fn refresh_permission_state(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn request_permission(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()> {
        // Your delivery logic here
        Ok(())
    }
}
```

A new `NotificationBackendKind` variant also needs a `Display` arm in `service/types.rs`.

### Step 2: Register the module

In `backend/mod.rs`:

```rust
mod my_backend;
pub use my_backend::MyBackend;
```

### Step 3: Wire it into the service

In `select_primary_backend()` in `service/backend_service.rs`, return your backend for the target platform. Add this near the top of the function:

```rust
#[cfg(target_os = "my_platform")]
return (Some(Arc::new(MyBackend) as Arc<dyn NotificationBackend>), None);
```

`NotificationService::send()` tries the primary, then the secondary. Loop over a `Vec` of backends in `send()` if you need more tiers.

## Testing notifications

Tests do not need real OS notifications. Build the service with `NotificationService::with_backends(primary, secondary, None, None)` and fake backends. Install it in a `NativeNotificationState` with a snapshot from `NotificationRuntimeSnapshot::new`. Then call `send_from_window` and check the inbox with `inbox::with_items`. For the test harness and mocking globals, see the [Testing](/docs/testing/) page.

Log events use the `gpui_starter::notifications` target. Some use sub-targets such as `gpui_starter::notifications::user_notify`.

## Common patterns

### Show a notification after a long-running task

```rust
let window_handle = window.window_handle();
cx.spawn(async move |cx| {
    some_async_work().await;
    cx.update(|cx| {
        let _ = cx.update_window(window_handle, |_, window, cx| {
            let request = NotificationRequest::foreground("Task done", "Your file has been exported");
            send_from_window(request, window, cx);
        });
    });
}).detach();
```

### Conditionally show interactive buttons

Check `can_send_interactive` before offering actions or reply. It is true when `UserNotifyBackend` is active, on macOS and Windows.

```rust
let snap = notifications::snapshot(cx);
if snap.capabilities.can_send_interactive {
    let request = NotificationRequest::action_buttons("New message", "From: Alice");
    send_from_window(request, window, cx);
} else {
    let request = NotificationRequest::foreground("New message", "From: Alice");
    send_from_window(request, window, cx);
}
```

### Display the inbox unread count

```rust
let unread = notifications::inbox::unread_count(cx);
// Use `unread` to render a badge next to the Notifications nav item
```
