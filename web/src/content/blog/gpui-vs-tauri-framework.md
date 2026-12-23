---
title: "GPUI vs Tauri: which Rust desktop framework to use"
description: "GPUI draws the interface in Rust; Tauri pairs a web frontend with a Rust backend. Compare platforms, webviews, app size, code and when to choose each one."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, Tauri, comparison]
draft: false
---

Choose Tauri if you want a web frontend, a Rust backend and support for iOS or Android. Choose GPUI if you want to write a desktop interface in Rust without a webview. Both run on macOS, Windows and Linux.

## Architecture: system webview or native drawing

[Tauri](https://v2.tauri.app/start/) shows an HTML, CSS and JavaScript frontend in the operating system's webview. Rust code runs behind it, and the frontend calls that code through commands.

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

GPUI has no webview, DOM or JavaScript runtime. Your Rust code describes the elements and GPUI draws them.

## GPUI and Tauri compared

| | GPUI 0.3.0 | Tauri 2 |
|---|---|---|
| Interface | Rust | HTML, CSS and JavaScript |
| Application logic | Rust | Rust, called from the frontend |
| Rendering | GPUI's own renderer | WebView2, WKWebView or WebKitGTK |
| macOS, Windows, Linux | Yes | Yes |
| iOS and Android | iOS experimental | Yes |
| Browser | Yes, through WebAssembly | Reuse the frontend as a website |
| Components | gpui-kit or your own | Any web component library |
| Stability | Pre-1.0 | Stable 2.x; [version 3 is in alpha](https://github.com/tauri-apps/tauri/releases) |

## Calling Rust from the interface

In Tauri, a command is a Rust function that JavaScript can call:

```rust
#[tauri::command]
fn process_data(input: String) -> String {
    format!("Processed: {}", input.to_uppercase())
}
```

```javascript
import { invoke } from "@tauri-apps/api/core";

const result = await invoke("process_data", { input: "hello" });
```

Register the command with `tauri::generate_handler!` in the app builder. Arguments and ordinary return values are [serialized as JSON](https://v2.tauri.app/develop/calling-rust/). Tauri has a separate response type for large binary data.

In GPUI, the click handler changes Rust state directly:

```rust
use gpui_kit::component::button::*;
use gpui_kit::*;

struct Processor {
    input: String,
    output: String,
}

impl Render for Processor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Button::new("process")
                    .label("Process")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.output = format!("Processed: {}", this.input.to_uppercase());
                        cx.notify();
                    })),
            )
            .child(self.output.clone())
    }
}
```

There is no process or language boundary between the view and its state. Slow work still belongs on a background task so that it does not block the interface.

## Rendering consistency

Tauri's rendering engine depends on the platform. Its [webview documentation](https://v2.tauri.app/reference/webview-versions/) explains that WebView2 on Windows is based on Chromium and updates itself, while macOS updates WebKit with the operating system. Test CSS and browser APIs on each platform you support.

GPUI uses the same elements and layout on every desktop. Text rendering still uses platform text systems on macOS and Windows, so glyphs can differ.

## App size and performance

Tauri does not bundle a browser. Its documentation says a [minimal app can be under 600 KB](https://v2.tauri.app/start/). Your frontend, assets and Rust crates add to that.

GPUI includes its renderer in the executable. A stripped GPUI 0.2.2 counter was 3.7 MB in [MyGo's benchmark](https://mygo.run/benchmarks). A minimal Tauri app can therefore be smaller than a minimal GPUI app.

For interaction speed and memory, [gui-bench](https://github.com/zortax/gui-bench) contains the same dashboard for gpui-kit and Tauri. Run it on your target hardware. A webview's memory use also depends on the frontend, so small sample apps can mislead.

## When to choose Tauri

- You already have a web frontend or a web team.
- You need iOS or Android.
- You want npm component libraries.
- You need a stable major version and [official plugins](https://v2.tauri.app/plugin/).

## When to choose GPUI

- You want one language for the interface and the logic.
- The app needs custom drawing, large lists or editor-like text.
- You want to avoid differences between system webviews.
- You can handle breaking changes before version 1.0.

## Start a project

For Tauri, follow its [project creation guide](https://v2.tauri.app/start/create-project/).

For GPUI, [gpui-starter](https://github.com/freeoxide/gpui-starter) is a template with navigation, themes, translations, forms and SQLite. See [getting started](/docs/getting-started/), then the [architecture](/docs/architecture/). If you are comparing native Rust options, read [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/).
