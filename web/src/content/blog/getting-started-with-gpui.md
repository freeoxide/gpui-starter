---
title: "Getting started with GPUI: Hello World to async"
description: "Build a first GPUI app in Rust: install the crates, open a Hello World window, add a click counter, load data asynchronously, and plan what comes next."
date: 2026-05-09
updated: 2026-12-22
tags: [GPUI, Rust, desktop, tutorial, beginner]
draft: false
---

To start with GPUI, add the `gpui` and `gpui_platform` crates to a Cargo project, write a struct that implements `Render`, and open a window with it. This tutorial does that, then adds a click counter and an async task. The code targets GPUI 0.3.0. GPUI is pre-1.0, so other releases may need changes.

GPUI is the GPU-accelerated Rust UI framework behind the [Zed](https://zed.dev) editor. It [runs on macOS, Windows, Linux and the web](https://github.com/zed-industries/gpui), drawing with Metal, Direct3D 11 or wgpu.

If you want a finished app to modify instead of an empty project, skip to [starting from gpui-starter](#start-from-gpui-starter-instead).

## Install the prerequisites

Install Rust with [rustup](https://rustup.rs/), then the native tools for your platform:

- **macOS:** full Xcode, not only the Command Line Tools, because GPUI [compiles Metal shaders at build time](https://gpui.rs/docs/platforms/macos/).
- **Windows:** the [MSVC C++ build tools and a Windows SDK](https://gpui.rs/docs/platforms/windows/), and a GPU driver that supports Direct3D 11.
- **Linux:** the Wayland, X11, Fontconfig and Vulkan loader packages [listed per distribution](https://gpui.rs/docs/platforms/linux/), plus a GPU driver.

## Create the project

```bash
cargo new hello-gpui
cd hello-gpui
cargo add gpui@0.3.0 gpui_platform@0.3.0 --features gpui_platform/font-kit,gpui_platform/wayland,gpui_platform/x11
```

`gpui` holds the UI types. `gpui_platform` picks the backend for the current OS. `font-kit` enables text rendering on macOS, and `wayland` and `x11` enable the two Linux backends.

## Open a Hello World window

Replace `src/main.rs`:

```rust
use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, rgb, size,
};
use gpui_platform::application;

struct HelloWorld;

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .text_xl()
            .child("Hello, GPUI!")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(480.), px(320.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Hello GPUI".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_window, cx| cx.new(|_| HelloWorld),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

Run it with `cargo run`. The first build compiles GPUI and its dependencies, so it takes much longer than later builds.

- `application().run(...)` starts the event loop and passes an `App`, the root context.
- `cx.open_window(...)` is asynchronous and returns a `Task`. Dropping a pending task cancels the window, so call `detach_and_log_err`.
- `cx.new(...)` creates an `Entity<HelloWorld>`, a handle to state owned by the `App`. An entity whose type implements `Render` is a view.
- `div()` is a container. Layout is flexbox, and the style methods follow Tailwind's names.

Older tutorials use `ViewContext`, `AppContext` as a struct, `cx.new_view` and `App::new()`. Those names do not exist in GPUI 0.3.0. Use `Context<T>` with a separate `Window` argument, `cx.new` and `application()`.

## Add state and a click handler

A view keeps its state in struct fields:

```rust
struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0xffffff))
            .child(format!("Clicked {} times", self.count))
            .child(
                div()
                    .id("increment")
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(0x3b82f6))
                    .text_color(rgb(0xffffff))
                    .cursor_pointer()
                    .child("Click me")
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

In `main`, build this view instead:

```rust
|_window, cx| cx.new(|_| Counter { count: 0 }),
```

Three details matter:

1. `on_click` needs an element with an `.id(...)`. Without one, the code does not compile.
2. `cx.listener` wraps a closure so that it receives `&mut Self`, the event, the window and the context.
3. `cx.notify()` tells GPUI that the view changed. Without it, the new count is stored but not drawn.

## Load data without blocking the UI

`render` is synchronous. Start slow work with `cx.spawn` and write the result back through the entity:

```rust
use std::time::Duration;

use gpui::SharedString;

struct Greeting {
    text: Option<SharedString>,
}

impl Greeting {
    fn new(cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;

            this.update(cx, |this, cx| {
                this.text = Some("Loaded".into());
                cx.notify();
            })
            .ok();
        })
        .detach();

        Self { text: None }
    }
}

impl Render for Greeting {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.text.clone().unwrap_or_else(|| "Loading...".into()))
    }
}
```

Create it with `cx.new(Greeting::new)`.

`cx.spawn` polls the future on the main thread, so do not run heavy computation in it. Use `cx.background_spawn` for that. `this` is a weak handle, and `update` returns an error if the view has been dropped. Dropping the `Task` cancels the work, which is why the example detaches it. The [GPUI async guide](https://gpui.rs/docs/concepts/async/) covers the rules.

GPUI's executor is not Tokio. A library that needs a Tokio runtime, such as async `reqwest`, needs one you create yourself. gpui-starter keeps its runtime in `src/services/tokio_runtime.rs`.

## Start from gpui-starter instead

[gpui-starter](https://github.com/freeoxide/gpui-starter) is a template with navigation, themes, translations, settings and storage already connected. It pins a nightly toolchain:

```bash
rustup toolchain install nightly-2026-10-31
git clone https://github.com/freeoxide/gpui-starter.git my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default build opens an app with nine pages. `--no-default-features` builds the four core pages. The [getting started guide](/docs/getting-started/) lists the Linux packages and Windows setup, and the [project generator](/docs/cli/) creates a project with only the modules you choose.

The starter imports GPUI through `gpui-kit`, which re-exports it and adds buttons, inputs, sidebars and other components. There, write `use gpui_kit::*;` where this tutorial uses `gpui`.

| File | Contents |
|---|---|
| `src/main.rs`, `src/web.rs` | Entry point and bootstrap |
| `src/app/init.rs` | Startup order and key bindings |
| `src/app/window.rs` | Main window options |
| `src/shell/page.rs` | The `Page` enum behind the sidebar |
| `src/features/pages/` | One module per page |
| `themes/*.json` | Theme files |
| `locales/*.yml` | Translations |

## Next steps

- [Sidebar navigation](/blog/sidebar-navigation-gpui/) for apps with more than one page
- [A theme system with hot reload](/blog/theme-system-gpui-tutorial/) to replace hardcoded colors
- [Architecture](/docs/architecture/) for how the starter uses entities, globals and events
- [Testing](/docs/testing/) for tests that run views without a real window
