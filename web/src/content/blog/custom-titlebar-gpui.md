---
title: "Custom title bar in GPUI for macOS, Windows and Linux"
description: "Replace the native title bar in a GPUI app: window options, drag regions, macOS traffic lights, Windows and Linux controls, and clickable content."
date: 2026-05-13
updated: 2026-12-22
tags: [GPUI, Rust, design]
draft: false
---

To use a custom title bar in GPUI, make the native one transparent in `WindowOptions`, draw your own bar at the top of the root view, and restore what the native bar did: dragging, double-click and window buttons. `gpui-kit` has a `TitleBar` component that handles this on macOS, Windows and Linux. This post shows how to use it and what it does internally, based on `gpui-kit` 1.0.0 and [gpui-starter](https://github.com/freeoxide/gpui-starter).

## Set the window options

Start from the component's defaults:

```rust
use gpui_kit::component::TitleBar;
use gpui_kit::*;

let options = WindowOptions {
    #[cfg(target_os = "linux")]
    window_decorations: Some(WindowDecorations::Client),
    ..TitleBar::window_options()
};
```

`TitleBar::window_options()` sets two things:

- `titlebar` becomes transparent, has no title, and puts the macOS traffic lights at (9, 9).
- `app_owns_titlebar_drag: true` tells macOS that the app moves the window itself. Without it, AppKit also handles title bar double-clicks and can delay clicks.

A transparent title bar applies to macOS and Windows. On Linux, ask for client-side decorations instead. The compositor can refuse, and `TitleBar` then hides its own buttons so that they do not appear twice.

gpui-starter sets its options in `src/app/window.rs`. It uses `TitleBar::title_bar_options()`, which covers the first item only.

## Render the bar

Put `TitleBar` first in the root column:

```rust
use gpui_kit::component::{TitleBar, v_flex};

v_flex()
    .size_full()
    .child(TitleBar::new().child("My App"))
    .child(content)
```

The bar is 34 pixels high. Its left padding is 80 pixels on macOS, to clear the traffic lights, and 12 pixels elsewhere. Its colors come from the `title_bar.background` and `title_bar.border` [theme tokens](/docs/themes/).

## How dragging works

If you write your own bar, this is the main part to copy. A press sets a flag, and the first movement passes the drag to the OS. Simplified from the component:

```rust
.on_mouse_down(
    MouseButton::Left,
    window.listener_for(&state, |state, _, window, _| {
        state.should_move = !window.default_prevented();
    }),
)
.on_mouse_up(
    MouseButton::Left,
    window.listener_for(&state, |state, _, _, _| {
        state.should_move = false;
    }),
)
.on_mouse_move(window.listener_for(
    &state,
    |state, event: &MouseMoveEvent, window, _| {
        if event.pressed_button != Some(MouseButton::Left) {
            state.should_move = false;
            return;
        }
        if state.should_move {
            state.should_move = false;
            window.start_window_move();
        }
    },
))
```

Waiting for movement keeps a plain click from starting a drag. The OS then moves the window. The component also marks the bar with `WindowControlArea::Drag`.

## Keep buttons clickable

A press on a control must not move the window. The component ignores a press if the control under it prevented the default action, as the kit's `Button` does. For your own controls, stop the event:

```rust
div()
    .flex()
    .items_center()
    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    .child(search_button)
    .child(settings_button)
```

gpui-starter wraps its whole right-hand group this way, so the gaps between buttons do not drag either.

## Platform differences

| | macOS | Windows | Linux |
|---|---|---|---|
| Window buttons | Drawn by the system | Drawn by `TitleBar`, clicks handled through `WindowControlArea` | Drawn by `TitleBar`, with its own click handlers |
| Double-click | Follows the system setting through `titlebar_double_click()` | Not handled by the component | `zoom_window()` |
| Right-click | No component handler | No component handler | Opens the window menu |

On Linux, the component also follows the desktop's button layout, so buttons can be on the left. It leaves out minimize or maximize if the window manager does not support them.

## What gpui-starter puts in the bar

`AppTitleBar` in `src/shell/title_bar.rs` has the app menu bar on the left. On the right are the theme name, an appearance menu for font size and corner radius, search, notifications and the account menu. The theme name is hidden when the window is narrower than 640 pixels:

```rust
let show_theme_label = window.viewport_size().width >= px(640.);
```

Icon-only buttons have no visible text, so each has an `accessibility_label`. `AppRoot` stores the bar as an `Entity<AppTitleBar>` and renders it above the [sidebar and content](/blog/sidebar-navigation-gpui/).

## Test before shipping

- Drag from empty space, then from each button.
- Double-click empty space.
- Maximize, restore and enter full screen.
- On Linux, try both Wayland and X11, and a desktop that draws its own decorations.
- If you change the bar's height, set a new `traffic_light_position` so the macOS buttons stay centered.
