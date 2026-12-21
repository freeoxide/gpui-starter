---
question: "How do I add a system tray icon to a Rust desktop app on macOS?"
description: "gpui-starter ships a menu-bar tray icon built with the tray-icon crate. On macOS a left-click toggles the charts popover; on Windows the tray carries a right-click menu."
category: "Features"
order: 10
---

gpui-starter includes a menu-bar tray icon that stays visible while the app runs. On macOS, left-clicking it toggles the charts popover at the click position. On Windows, the tray carries a right-click menu (including the [command launcher](/docs/command-launcher/) action).

## What actually happens when you click

The tray lives in `src/platform/desktop_shell/tray/` (compiled for macOS and Windows). On macOS:

1. The `tray-icon` crate fires a `TrayIconEvent::Click` through a channel receiver.
2. A pump parked on that receiver (no periodic wake-ups) maps a left-button release to `TrayAction::ToggleCharts { x }`, toggling the charts popover at the click x position.
3. The Alt+Space hotkey has its own forwarder thread (`src/platform/input/shortcuts.rs`) feeding the same action pump, so the tray click and the keyboard shortcut share the same action path.

The icon itself is the brand G ring rendered entirely in Rust as a 36px RGBA template image (no asset file on disk). It uses `with_icon_as_template(true)` so macOS adapts it to light and dark menu bar appearances automatically.

## The code

```rust
// src/platform/desktop_shell/tray/macos.rs
// Left-button release toggles the charts popover at the click's x position;
// no menu is attached on macOS, so every other event is ignored.
fn action_from_tray_event(event: &TrayIconEvent) -> Option<TrayAction> {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        rect,
        ..
    } = event
    {
        return Some(TrayAction::ToggleCharts { x: rect.position.x });
    }
    None
}
```

Setup is called once during startup from `src/web.rs`:

```rust
crate::tray::setup(cx);
```

## Dependencies

The tray uses two crates from the Tauri team:

- `tray-icon` v0.24 wraps `NSStatusItem` on macOS, the system tray on Linux, and the notification area on Windows. In gpui-starter it is configured with `default-features = false` to keep the binary small.
- `global-hotkey` v0.8 registers the Alt+Space shortcut on its own forwarder thread feeding the same action pump as tray clicks.

Both are cross-platform. The tray setup compiles for macOS and Windows (`src/platform/desktop_shell/mod.rs`); the crates themselves are not macOS-only.

## Removing or customizing the tray

To remove the tray icon, delete the `crate::tray::setup(cx)` call in `src/web.rs`, remove the `pub use platform::desktop_shell::tray` re-export in `src/lib.rs`, and remove the `tray` module from `src/platform/desktop_shell/mod.rs`. Nothing else depends on it.

On Windows, left-click opens the launcher and the right-click menu carries Show / Charts / Settings / Quit. On macOS no menu is attached, so a left-click toggles the charts popover at the click position instead of showing a context menu.

## Related

- [Command launcher docs](/docs/command-launcher/) for the popup window that the tray click opens
- [System tray Rust macOS tutorial](/blog/system-tray-rust-macos-tutorial/) for a standalone walkthrough of adding a tray icon from scratch
- [Architecture overview](/docs/architecture/) for how the tray fits into the platform shell layer
- [Single-instance apps in Rust](/blog/single-instance-rust-app/) for how the tray coexists with the single-instance lock
