---
title: "GPUI vs Blinc: entities or reactive signals on wgpu"
description: "Compare GPUI 0.3 and Blinc 0.7 on rendering, state management, CSS theming, statecharts, mobile/web targets and code examples."
date: 2026-12-28T10:00:00Z
tags: [Rust, GPUI, comparison, Blinc]
draft: false
---

Blinc fits projects that want pure-Rust `wgpu` rendering with fine-grained signals, CSS stylesheets, spring animations and Android/iOS targets. GPUI fits desktop apps centered on text editing, large lists or Zed's rendering lineage.

Details checked December 28, 2026.

## Two ways to build a Rust GPU UI

[Blinc](https://blinc.rs) (`project-blinc/Blinc`) renders everything with `wgpu` using signed distance fields (SDF) and custom shaders. Crates are split across `blinc`, `blinc_app`, `blinc_gpu`, `blinc_core`, `blinc_canvas_kit` and `blinc_game_kit`, with `blinc_app` in the [0.7.x series on crates.io](https://crates.io/crates/blinc_app) under MIT OR Apache-2.0. It targets macOS, Windows, Linux, Android, iOS and WebGPU/WebAssembly. State runs through fine-grained signals and Harel statecharts, paired with shadcn-style `cn::` components and external CSS themes.

GPUI is Apache-2.0, powers Zed and Delta, and hit [0.3.0 on crates.io](https://crates.io/crates/gpui) on December 9, 2026. Its [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS (Metal), Windows (DirectX 11), Linux (wgpu) and WebAssembly, with experimental iOS support. Both frameworks are pre-1.0 and can break APIs between releases.

| | GPUI 0.3.0 | Blinc (`blinc_app` 0.7.x) |
|---|---|---|
| Rendering | Metal, Direct3D 11, wgpu | wgpu (SDF + custom shaders) |
| State model | Entities and `cx.notify()` | Fine-grained signals and `computed` |
| Styling | Tailwind-like Rust method chains | Builder methods plus CSS stylesheets (`app.css`) |
| Widget interaction | Rust handlers and entity state | Built-in Harel statecharts |
| Animation | Manual / frame-driven | Spring physics built in |
| Desktop | macOS, Windows, Linux | macOS, Windows, Linux |
| Mobile | iOS experimental | Android, iOS |
| Web | WebAssembly | WebGPU / WebAssembly |
| Components | gpui-kit or your own | Built-in `cn::` bundle |
| License | Apache-2.0 | MIT / Apache-2.0 |
| Maturity | Pre-1.0, powers Zed | Pre-1.0, newer ecosystem |

## Counter code side by side

From the [Blinc documentation](https://blinc.rs):

```rust
use blinc::{
    app::windowed::{WindowedApp, WindowedContext},
    cn,
    layout::IntoReactive,
    prelude::*,
};

fn build_ui(ctx: &mut WindowedContext) -> Div {
    let count = ctx.use_signal(0i32);
    let displayed = computed(move |g| g.get(count).unwrap_or_default().to_string());

    div()
        .class("counter")
        .child(cn::h2("Counter"))
        .child(Text::bound(displayed.into_reactive()).class("counter-value"))
        .child(
            div()
                .class("counter-actions")
                .child(counter_button(count, "Decrease", -1))
                .child(counter_button(count, "Increase", 1)),
        )
}

fn counter_button(count: Signal<i32>, label: &'static str, delta: i32) -> impl ElementBuilder {
    cn::button(label).on_click(move |_| {
        count.update(|value| value + delta);
    })
}
```

The theme bundle loads a stylesheet via `cn::cn_bundle().with_css(include_str!("app.css"))`, keeping colors and spacing outside Rust logic if you want.

In GPUI with `gpui-kit`, styling and state stay inside the view struct:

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

## Renderer, production history and benchmarks

Using `wgpu` on every target makes Blinc's custom shader and mobile story simpler. GPUI picks Metal on macOS and DirectX 11 on Windows, reserving `wgpu` for Linux and the web, and Zed has exercised its text shaping, keyboard handling and complex layouts in production. Blinc has a much smaller public app footprint so far.

No primary-source benchmark compares Blinc 0.7.x and GPUI 0.3.0 on the same app. Neither uses a webview or JavaScript runtime. Build your hardest screen in both (large table, heavy text shaping or custom shaders) and measure CPU, GPU and frame pacing on real hardware. Pin crate versions in `Cargo.toml` and `Cargo.lock` either way.

## Which one fits better

Go with Blinc if you want reactive signals, CSS stylesheets, built-in statecharts, spring physics or Android and iOS builds from pure Rust. Go with GPUI for desktop tools with heavy text, editors or large tables, direct Metal/Direct3D 11 backends and Zed's desktop track record.

For GPUI, start with [gpui-starter](/docs/getting-started/). Related comparisons: [GPUI vs Rune](/blog/gpui-vs-rune/), [GPUI vs Freya](/blog/gpui-vs-freya/) and the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
