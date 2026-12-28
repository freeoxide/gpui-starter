---
title: "GPUI vs Makepad: pure Rust builders or live_design DSL"
description: "Compare GPUI 0.3 and Makepad (makepad-widgets 1.0) on DSL vs Rust views, GPU backends, mobile/WebGL tooling, licenses and code examples."
date: 2026-12-28T12:00:00Z
tags: [Rust, GPUI, comparison, Makepad]
draft: false
---

Makepad is built for custom shaders, live-reloaded UI layouts and cross-compiling to desktop, iOS, Android and WebGL with `cargo-makepad`. GPUI keeps your UI in plain Rust without a custom DSL.

Details checked December 28, 2026.

## Makepad's stack vs GPUI's stack

[Makepad](https://makepad.rs) (`makepad/makepad`) renders directly on the GPU with its own shader pipeline: Metal on macOS, DirectX 11 on Windows and OpenGL on Linux, plus iOS, Android and WebAssembly/WebGL. The repository is MIT-licensed, and published crates like [`makepad-widgets`](https://crates.io/crates/makepad-widgets) (version `1.0.0`) are listed as MIT OR Apache-2.0.

Layout and styling live inside `live_design!` blocks, a hot-reloadable DSL embedded in Rust files and bound back to structs via `#[live]` and `#[rust]` attributes.

GPUI is Apache-2.0, powers Zed and Delta, and reached [0.3.0 on crates.io](https://crates.io/crates/gpui) on December 9, 2026. Its [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS (Metal), Windows (DirectX 11), Linux (wgpu) and WebAssembly, with experimental iOS support.

| | GPUI 0.3.0 | Makepad |
|---|---|---|
| UI definition | Rust method chains (`div().flex()`) | `live_design!` DSL bound to Rust structs |
| Rendering | Metal, Direct3D 11, wgpu | Metal, DirectX 11, OpenGL, WebGL |
| Hot reload | `hot-reload` feature with `dx serve --hot-patch` | Built into Live Design |
| Desktop | macOS, Windows, Linux | macOS, Windows, Linux |
| Mobile | iOS experimental | iOS and Android via `cargo-makepad` |
| Web | WebAssembly | WebAssembly / WebGL |
| License | Apache-2.0 | MIT (crates MIT / Apache-2.0) |
| Components | gpui-kit or custom | `makepad-widgets` and community kits |
| Proven use case | Zed editor, Delta | Creative tools, IDEs, cross-platform apps |

## How a counter looks in each

Makepad puts layout in `live_design!` and state on `#[rust]` fields:

```rust
use makepad_widgets::*;

live_design! {
    use link::theme::*;
    use link::shaders::*;
    use link::widgets::*;

    App = {{App}} {
        ui: <Root> {
            main_window = <Window> {
                body = <View> {
                    flow: Down,
                    spacing: 20,
                    align: { x: 0.5, y: 0.5 },

                    button_1 = <Button> { text: "Click to Count" }
                    label_1 = <Label> { text: "Counter: 0" }
                }
            }
        }
    }
}

#[derive(Live, LiveHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    counter: usize,
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(id!(button_1)).clicked(actions) {
            self.counter += 1;
            self.ui
                .label(id!(label_1))
                .set_text_and_redraw(cx, &format!("Counter: {}", self.counter));
        }
    }
}
```

Fields tagged `#[live]` bind to the DSL. Fields tagged `#[rust]` hold regular Rust state.

GPUI keeps layout, styling and click handlers in one `render` method:

```rust
use gpui_kit::component::button::*;
use gpui_kit::*;

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(format!("Count: {}", self.count))
            .child(
                Button::new("increment")
                    .primary()
                    .label("Click to Count")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

## Day-to-day friction

With Makepad, UI layout, colors and shaders reload without waiting for a full Rust compile, and mobile/WebGL tooling ships through `cargo-makepad`. You do have to learn its DSL syntax, derive macros (`Live`, `LiveHook`, `id!`), and the boundary where DSL declarations meet Rust code.

GPUI keeps autocomplete, refactoring and compiler errors in standard Rust through `rust-analyzer`. UI iteration is slower unless you wire up `dx serve --hot-patch`, and mobile deployment tooling lags behind Makepad.

No independent benchmark currently compares identical apps across GPUI 0.3.0 and current Makepad, so measure compile times, binary size, idle CPU and scrolling on your own hardware.

## Which one to pick

Use Makepad for live-reloaded DSL layout, custom shaders or apps that must target iOS, Android and WebGL from day one. Use GPUI if you want plain Rust types and `rust-analyzer` everywhere, desktop-first tooling, and `gpui-kit` components.

Try GPUI with [gpui-starter](/docs/getting-started/). See also [GPUI vs Rune](/blog/gpui-vs-rune/), [GPUI vs Blinc](/blog/gpui-vs-blinc/) and the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
