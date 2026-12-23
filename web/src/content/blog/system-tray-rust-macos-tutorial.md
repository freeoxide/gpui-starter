---
title: "Add a macOS menu bar icon to a Rust app with tray-icon"
description: "Add a macOS menu bar (tray) icon to a Rust app with the tray-icon crate: template images, click events, native menus, and Windows and Linux differences."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, macOS, tutorial]
draft: false
---

Use the [`tray-icon`](https://github.com/tauri-apps/tray-icon) crate to put an icon in the macOS menu bar. Create it on the main thread once the event loop is running, mark the image as a template, and keep the returned `TrayIcon` alive. This tutorial covers version 0.24, then shows how [gpui-starter](https://github.com/freeoxide/gpui-starter) connects it to GPUI.

## Add the crate

```toml
[target.'cfg(any(target_os = "macos", target_os = "windows"))'.dependencies]
tray-icon = { version = "0.24", default-features = false }
```

The default features, `gtk` and `libxdo`, are for Linux. Leave them on if you build a Linux tray.

## Create a template image

macOS colors menu bar icons to suit the background. For that to work, the image must be a template: [black and clear only, with alpha for opacity](https://developer.apple.com/documentation/appkit/nsimage/istemplate). This draws a filled circle:

```rust
fn build_icon() -> tray_icon::Icon {
    const SIZE: usize = 36;
    let center = SIZE as f32 / 2.0;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let distance = (dx * dx + dy * dy).sqrt();
            let alpha = (14.0 - distance).clamp(0.0, 1.0);
            rgba[(y * SIZE + x) * 4 + 3] = (alpha * 255.0) as u8;
        }
    }

    tray_icon::Icon::from_rgba(rgba, SIZE as u32, SIZE as u32)
        .expect("buffer length matches the icon size")
}
```

`tray-icon` scales the image to 18 points high on macOS, so 36 pixels is exact on a 2x Retina display.

`Icon::from_rgba` expects raw pixels, not an encoded file. To use a PNG, decode it first, for example with the `image` crate:

```rust
let image = image::load_from_memory(include_bytes!("../assets/tray.png"))?.into_rgba8();
let (width, height) = image.dimensions();
let icon = tray_icon::Icon::from_rgba(image.into_raw(), width, height)?;
```

## Create the tray icon

```rust
use tray_icon::TrayIconBuilder;

let tray = TrayIconBuilder::new()
    .with_icon(build_icon())
    .with_icon_as_template(true)
    .with_tooltip("My app")
    .with_menu_on_left_click(false)
    .build()?;
```

- Call this on the main thread, after the event loop has started. Off the main thread, `build` returns an error on macOS.
- Dropping `tray` removes the icon. Store it for the life of the app, or leak it with `Box::leak(Box::new(tray))`.
- `with_menu_on_left_click(false)` matters only if the icon has a menu. It leaves the left click free for your own action.

## Handle clicks

Events arrive on a global channel. A thread can block on it, which avoids polling with a timer:

```rust
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

std::thread::spawn(move || {
    while let Ok(event) = TrayIconEvent::receiver().recv() {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = tx.send(TrayAction::Clicked);
        }
    }
});
```

`tx` is the sender of a channel you create, and `TrayAction` is your own enum. Check for `Up`, since a click also sends a `Down` event. Do not touch the UI from this thread.

In GPUI, receive the actions in a foreground task. With a `flume` channel:

```rust
cx.spawn(async move |cx| {
    while let Ok(action) = rx.recv_async().await {
        cx.update(|cx| apply_action(action, cx));
    }
})
.detach();
```

With winit or tao, use `TrayIconEvent::set_event_handler` and forward events through an `EventLoopProxy`, as the crate's README shows.

## Add a menu

`tray-icon` re-exports its menu types, so you do not need `muda` as a separate dependency:

```rust
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

let menu = Menu::new();
menu.append(&MenuItem::with_id("show", "Show Window", true, None))?;
menu.append(&PredefinedMenuItem::separator())?;
menu.append(&MenuItem::with_id("quit", "Quit", true, None))?;

let tray = TrayIconBuilder::new()
    .with_icon(build_icon())
    .with_icon_as_template(true)
    .with_menu(Box::new(menu))
    .build()?;
```

Menu clicks use a second channel, `MenuEvent::receiver()`. Match on `event.id().as_ref()`, which is the string passed to `with_id`.

## Windows and Linux differences

**Windows** shows the icon in full color, so a black template image can disappear on a dark taskbar. Supply a separate color icon.

**Linux** support [needs GTK, an appindicator library and a running GTK event loop](https://github.com/tauri-apps/tray-icon#platform-specific-notes). Tooltips are unsupported, and the icon may stay hidden until a menu is set. GNOME Shell needs an [extension](https://extensions.gnome.org/extension/615/appindicator-support/) to show tray icons. Do not make the tray the only way to reach your app there.

## How gpui-starter does it

The tray is off in the default build. Turn it on with two features, using the nightly from the [getting started guide](/docs/getting-started/):

```bash
cargo run --features platform-pack,menubar-charts
```

| | macOS | Windows |
|---|---|---|
| Code | `src/shell/tray/macos.rs` | `src/shell/tray/windows.rs` |
| Tooltip | System charts | GPUI Starter |
| Left click | Toggles a popover with system charts | Opens the command palette |
| Menu | None | Show Window, Charts, Open Settings, Quit |

`platform-pack` provides the tray. `menubar-charts` provides the charts, and without it a left click on macOS does nothing. The starter has no Linux tray.

`src/shell/tray/mod.rs` uses the pattern above: a named thread blocks on tray events, `flume` carries actions to a GPUI task, and the icon is leaked on purpose. If the icon cannot be created, the app logs the error, reports it as a capability status and keeps running.

## Keep the app running without a window

A tray icon is only useful if the process survives when its window closes. gpui-starter hides the app on macOS instead of closing the main window:

```rust
fn should_close_root_window(cx: &App) -> bool {
    if cfg!(target_os = "macos") {
        cx.hide();
        return false;
    }
    true
}
```

It is registered with `window.on_window_should_close` in `src/app/window.rs`. On Windows and Linux, the starter quits when its last window closes.

Background apps usually also need [single-instance handling](/blog/single-instance-rust-app/) and [notifications](/blog/notifications-rust-desktop-tutorial/).
