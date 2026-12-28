---
title: "GPUI vs Freya: Skia or custom GPU rendering in Rust"
description: "Compare GPUI 0.3 and Freya 0.5.4 on Skia vs Metal/Direct3D 11/wgpu, reactive state after Freya left Dioxus, AccessKit accessibility and code examples."
date: 2026-12-28T11:00:00Z
tags: [Rust, GPUI, comparison, Freya]
draft: false
---

Freya makes sense if you want Skia vector drawing, functional components with `use_state`, and AccessKit accessibility wired in. GPUI makes sense if you want Metal, DirectX 11 and wgpu rendering without pulling in Skia's C++ build step.

Details checked December 28, 2026.

## Freya left Dioxus in v0.4

[Freya](https://freyaui.dev) (`marc2332/freya`, under `freya-rs`) is an MIT-licensed Rust GUI library at version [0.5.4 on crates.io](https://crates.io/crates/freya).

Versions `0.1` through `0.3` sat on top of Dioxus core crates. Starting with `0.4`, Freya swapped Dioxus out for its own reactive runtime and its own layout engine (`torin`). Older write-ups describing Freya as "Dioxus + Skia" describe the old architecture.

Rendering runs through Skia (`rust-skia`), with Vulkan, OpenGL, Metal and software backends depending on the OS. AccessKit is integrated for screen readers and accessibility trees.

GPUI is Apache-2.0, powers Zed and Delta, and reached [0.3.0 on crates.io](https://crates.io/crates/gpui) on December 9, 2026. Its [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS (Metal), Windows (DirectX 11), Linux (wgpu) and WebAssembly, with experimental iOS support.

| | GPUI 0.3.0 | Freya 0.5.4 |
|---|---|---|
| Renderer | Metal, Direct3D 11, wgpu | Skia (`rust-skia`) |
| Layout engine | Taffy (flexbox and grid) | Torin |
| State model | Entities and `cx.notify()` | Own reactive runtime (`use_state`) |
| Dioxus dependency | None | Removed in v0.4 |
| Accessibility | Partial / evolving | AccessKit integration |
| Desktop | macOS, Windows, Linux | macOS, Windows, Linux |
| Build dependency | Rust + platform SDKs | Rust + Skia binaries / C++ toolchain |
| License | Apache-2.0 | MIT |
| Maturity | Pre-1.0, powers Zed | Pre-1.0, active |

## Code comparison

From [Freya's repository](https://github.com/marc2332/freya):

```rust
use freya::prelude::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(500., 450.)))
}

fn app() -> impl IntoElement {
    let mut count = use_state(|| 0);

    rect()
        .center()
        .spacing(8.0)
        .child(format!("Count: {}", count.read()))
        .child(
            Button::new()
                .on_press(move |_| {
                    *count.write() += 1;
                })
                .child("Increase"),
        )
}
```

In GPUI with `gpui-kit`:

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
                    .label("Increase")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

Both APIs rely on fluent Rust builders with no HTML or JSX macros. Freya re-runs components that read `use_state`. GPUI re-renders entities marked with `cx.notify()`.

## What Skia costs and buys you

Skia gives Freya mature 2D path rendering, gradients, shadows, image handling and a software fallback when GPU acceleration is missing. The catch is `rust-skia`: cold builds download prebuilt Skia binaries or compile C++, and CI caching or cross-compiling takes extra setup compared with pure-Rust crates.

GPUI skips Skia and draws directly with Metal, Direct3D 11 and `wgpu`. Desktop builds avoid the C++ Skia layer, though headless or driverless Linux environments still need a working Vulkan or software `wgpu` backend.

No independent benchmark runs the same app in both GPUI 0.3.0 and Freya 0.5.4 yet. Check cold build time, binary size, scroll smoothness and screen-reader output on your own prototype.

## Picking between them

Pick Freya if you want Skia's 2D vector drawing and software fallback, prefer functional components with `use_state`, or need AccessKit integration early. Pick GPUI if you want to avoid Skia in your build, need Zed's desktop text and layout track record, or want the component set in `gpui-kit`.

Start a GPUI project with [gpui-starter](/docs/getting-started/). See also [GPUI vs Blinc](/blog/gpui-vs-blinc/) and the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
