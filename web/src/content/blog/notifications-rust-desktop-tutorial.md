---
title: "Desktop notifications in Rust for macOS, Windows and Linux"
description: "Send desktop notifications from Rust with user-notify and notify-rust: macOS permissions, Windows identity, Linux daemons, fallbacks and a saved inbox."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, desktop, notifications, tutorial]
draft: false
---

For simple desktop notifications in Rust, use `notify-rust`. If you need macOS permission state, action buttons or replies, use the native APIs through a crate such as `user-notify`. In both cases, keep an in-app fallback, because the OS can refuse or hide a notification. This tutorial shows the smallest version, then the fallback design in [gpui-starter](https://github.com/freeoxide/gpui-starter).

## Send a notification

```bash
cargo add notify-rust
```

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    notify_rust::Notification::new()
        .appname("My App")
        .summary("Export finished")
        .body("report.pdf is ready")
        .show()?;
    Ok(())
}
```

`Ok` means the system accepted the request. It does not mean the user saw a banner: Do Not Disturb and per-app settings can hide it without an error.

## What each platform requires

**macOS.** By default, `notify-rust` 4.18 uses the older `NSUserNotificationCenter`. `UNUserNotificationCenter`, the current API, needs an app bundle with an identifier and the user's permission. The system asks once, and [later requests do not prompt again](https://developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications). After a refusal, the user has to change it in System Settings.

**Windows.** Toasts are tied to an AppUserModelID. For an app without a package, Windows drops toasts silently when that ID has no Start Menu shortcut. gpui-starter creates the shortcut in `src/platform/toast_identity.rs`.

**Linux.** Notifications go over D-Bus to a daemon that owns `org.freedesktop.Notifications`. Desktop environments normally run one. A minimal window manager may not, and then sending fails.

## Put backends behind a trait

A trait keeps platform code away from the code that sends. This is the one in `src/services/notifications/backend/mod.rs`:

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

`capabilities()` lets the UI hide what a backend cannot do, such as a permission button on Linux.

| Platform | Primary | Secondary |
|---|---|---|
| macOS | `user-notify` | `notify-rust` |
| Windows | WinRT toasts | `notify-rust` |
| Linux | None by default | `notify-rust` |

On Linux, the optional `notifications-portal` feature adds an XDG portal backend for sandboxed builds such as Flatpak.

## Check the macOS bundle first

Under plain `cargo run` there is no bundle identifier, so the native backend cannot work. The starter checks before creating it:

```rust
use objc2_foundation::NSBundle;

match NSBundle::mainBundle().bundleIdentifier() {
    Some(_) => Ok(()),
    None => Err("macOS bundle identifier missing; launch the bundled app".to_string()),
}
```

It then uses `notify-rust` and reports the reason in its settings. To test native notifications during development, build and run the ad-hoc signed development bundle:

```bash
scripts/run-macos-dev-app.sh
```

Ask for permission when the user does something that needs it, not at first launch. In the starter:

```rust
notifications::request_permission_from_window(window, cx);
```

## Fall back in order

`NotificationService::send` tries the primary backend, then the secondary. Reduced to its logic:

```rust
let mut errors = Vec::new();

if let Some(primary) = &self.primary {
    match try_backend(self.runtime.as_ref(), primary, &request).await {
        Ok(()) => return delivered(primary.kind()),
        Err(err) => errors.push(err),
    }
}

match try_backend(self.runtime.as_ref(), &self.secondary, &request).await {
    Ok(()) => delivered(self.secondary.kind()),
    Err(err) => {
        errors.push(err);
        in_app_only(errors)
    }
}
```

`delivered` and `in_app_only` stand for building a `NotificationSendResult`. `try_backend` also turns a panic, or no reply within 15 seconds, into an error, so one stuck backend cannot block the chain.

The result has a `degraded` flag. It is true when the primary failed and the secondary worked, but not on Linux, where having no primary is normal.

## Decide when to show a toast

A toast inside the window helps only if the user is looking at the app, so each request has an importance:

| Importance | If native delivery fails |
|---|---|
| `ForegroundOnly` | Show an in-app toast and add an inbox entry |
| `BackgroundWorthy` | Add an inbox entry only |

Sending is one call, and the choice of backend stays hidden:

```rust
use crate::notifications::{NotificationRequest, send_from_window};

let request = NotificationRequest::foreground("Export finished", "report.pdf is ready");
send_from_window(request, window, cx);
```

The toast says that native delivery was unavailable and why. The original title and body are in the inbox.

## Add action buttons and replies

On macOS, register categories at startup and name one when sending:

```rust
user_notify::NotificationCategory {
    identifier: CATEGORY_REPLY.to_string(),
    actions: vec![user_notify::NotificationCategoryAction::TextInputAction {
        identifier: ACTION_REPLY.to_string(),
        title: "Reply".to_string(),
        input_button_title: "Send".to_string(),
        input_placeholder: "Type a reply".to_string(),
    }],
}
```

On Windows, the starter writes the buttons into the toast XML itself in `win_toast.rs`, because `user-notify` 0.4 does not support actions there. Its Linux backend sends no actions.

The starter only logs the responses. To act on them, change the callbacks in `src/services/notifications/backend/user_notify.rs`.

## Keep an inbox

Banners disappear, so the starter records every send attempt, delivered or not:

```rust
pub struct NotificationInboxItem {
    pub id: NotificationId,
    pub created_at: AppTimestamp,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub backend: String,
    pub error_summary: Option<String>,
}
```

It keeps the newest 200 items in `state.json`. The Notifications page lists them, and the status bar shows the unread count.

## Test the fallback

Build the service with fake backends through `NotificationService::with_backends`, and cover a failing primary, two failures and notifications turned off. Then check real banners by hand on each OS, including with Do Not Disturb on.

The [notifications reference](/docs/notifications/) documents every request type, capability and settings function.
