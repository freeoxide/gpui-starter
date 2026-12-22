---
title: "GPUI vs Slint: Rust code or UI markup?"
description: "GPUI and Slint compared: Rust views or .slint markup, supported platforms, renderers, live preview, licensing for closed-source apps and embedded support."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, Slint, comparison]
draft: false
---

Use Slint if you target embedded devices, want a visual live preview or prefer UI markup that is separate from Rust. Use GPUI if you want a desktop interface written entirely in Rust with direct control over rendering. Both support macOS, Windows and Linux, and both can be used in closed-source desktop apps without a fee.

| | GPUI 0.3 | Slint 1.19 |
|---|---|---|
| UI definition | Rust | `.slint` markup |
| Application code | Rust | Rust, C++, JavaScript, Python |
| Platforms | Desktop, web; iOS experimental | Desktop, mobile, web, embedded |
| Renderers | Metal, Direct3D 11, wgpu | FemtoVG, Skia, software, Qt |
| Built-in widgets | Few; use a component crate | Yes |
| Live preview | No | Yes |
| License | Apache-2.0 | GPLv3, royalty-free or commercial |
| API stability | Pre-1.0 | Stable 1.x |

## Code or markup

In GPUI, a view is a Rust struct with a `render` method:

```rust
use gpui::{Context, IntoElement, Render, Window, div, prelude::*};

struct Counter {
    count: i32,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(format!("Count: {}", self.count))
            .child(
                div()
                    .id("increment")
                    .child("Increment")
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

In Slint, the interface is a separate language compiled at build time:

```slint
import { Button, VerticalBox } from "std-widgets.slint";

export component Counter inherits Window {
    in-out property <int> count: 0;

    VerticalBox {
        Text { text: "Count: " + root.count; }
        Button {
            text: "Increment";
            clicked => { root.count += 1; }
        }
    }
}
```

Rust code then creates the generated type:

```rust
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = Counter::new()?;
    app.set_count(10);
    app.run()
}
```

`include_modules!` needs a `build.rs` that calls `slint_build::compile`. For small examples, the `slint::slint!` macro takes markup inline.

## State and updates

Slint properties are reactive: when `count` changes, bindings that use it update. Data that lives in Rust has to cross into Slint through generated setters, callbacks and models.

GPUI has no such boundary. State is a Rust struct held in an `Entity`, and you call `cx.notify()` after changing it. This is more manual, but the view can read any Rust type directly.

## Rendering

GPUI [draws with Metal on macOS, Direct3D 11 on Windows and wgpu on Linux](https://docs.rs/crate/gpui/0.3.0). It has no CPU renderer of its own.

Slint lets you [choose a renderer](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/). Its software renderer runs without a GPU, which is why it suits microcontrollers and older machines. We found no benchmark comparing the two on the same app.

## Tooling

Slint's live preview updates as you edit markup, and its editor extensions include it. A designer can adjust a layout without building the Rust app.

GPUI has no visual preview, and layout changes normally mean recompiling. The crate has a `hot-reload` Cargo feature, but GPUI Starter does not set it up. In exchange, you get one language, and refactoring tools work across UI and logic.

## Embedded support

Slint supports embedded Linux and microcontrollers, with [tested boards](https://docs.slint.dev/latest/docs/slint/guide/platforms/embedded/) from Espressif, STMicroelectronics and Raspberry Pi. The project says its runtime [fits in less than 300 KiB of RAM](https://slint.dev/). GPUI does not target microcontrollers.

## Licensing for proprietary apps

GPUI is Apache-2.0. Slint offers [three routes](https://slint.dev/pricing):

- GPLv3, for open source apps.
- A royalty-free license for proprietary desktop, mobile and web apps. You must credit Slint, and embedded systems are excluded.
- Commercial licenses, which cover proprietary embedded products. There is a free individual tier with a device limit.

Read the current license text before you ship.

## Which should you choose?

Choose Slint for device interfaces, for teams that mix languages, or when a stable 1.x API matters. Choose GPUI for editors and data-heavy desktop tools where your team wants to stay in Rust and can follow a changing API.

To compare more options, see the [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/).

## Try GPUI

Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
