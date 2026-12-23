---
question: "How do I add a system tray icon to a Rust app?"
description: "Use the tray-icon crate. gpui-starter has a working macOS and Windows tray in src/shell/tray/, enabled with the platform-pack Cargo feature."
category: "Features"
order: 10
---

Use the `tray-icon` crate. gpui-starter already wires it up in `src/shell/tray/`, for macOS and Windows only, behind the `platform-pack` feature. `platform-pack` is part of `full`, not the default `standard` build. The charts action needs `menubar-charts` as well; without it, the charts click does nothing. To run with both:

```bash
cargo run --features platform-pack,menubar-charts
```

On macOS, a left-click toggles the charts popover at the click position. On Windows, a left-click opens the [command launcher](/docs/command-launcher/), and a right-click opens a menu with Show Window, Charts, Open Settings and Quit.

## How a macOS click runs

1. `tray-icon` sends a `TrayIconEvent::Click` on a channel.
2. A thread in `src/shell/tray/macos.rs` waits on that channel and maps a left-button release to `TrayAction::ToggleCharts { x }`.
3. The action pump in `src/shell/tray/mod.rs` runs the action on the UI thread, which calls `features::menubar_charts::toggle_popover`.

Alt+Space does not use this path. `src/platform/input/shortcuts.rs` registers it with `global-hotkey` and it opens the command launcher.

## The icon

On macOS the icon is drawn in code as a 36 px template image, so macOS tints it for light and dark menu bars. No asset file is needed. On Windows it is a 16 px PNG from the embedded app icon set.

```rust
// src/shell/tray/macos.rs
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

Setup runs once at startup, under the same cfg, in `src/web.rs`:

```rust
crate::tray::setup(cx);
```

## Dependencies and platforms

- `tray-icon` 0.24, built with `default-features = false`.
- `global-hotkey` 0.8 is used by the shortcut module, not by the tray.
- Linux has no tray. `src/shell/mod.rs` compiles the module only on macOS and Windows, because tray-icon 0.24 needs a GTK loop that GPUI does not run.

## Removing the tray

To leave the tray out of a build, leave `platform-pack` off. To delete the code, make three edits, then delete `src/shell/tray/`.

1. Delete the `crate::tray::setup(cx);` call in `src/web.rs`.
2. Delete `pub use shell::tray;` in `src/lib.rs`.
3. Delete `pub mod tray;` in `src/shell/mod.rs`.

Afterwards nothing in `src/` uses `tray-icon` or `crossbeam-channel`. Remove both from `Cargo.toml`, including their `dep:` entries in the `platform-pack` feature. Keep `windows-registry`, which deep-link registration uses.

## Related

- [Command launcher](/docs/command-launcher/): the window a Windows left-click opens
- [System tray tutorial for macOS](/blog/system-tray-rust-macos-tutorial/): a standalone walkthrough
- [Architecture overview](/docs/architecture/): where the shell layer sits
