---
title: "GPUI vs Tauri: which Rust desktop framework to use"
description: "Compare GPUI 0.3 and Tauri 2 on architecture, performance, webviews, IPC, app size, developer experience, ecosystem and platform support."
date: 2026-06-05
updated: 2026-12-28
tags: [GPUI, Tauri, comparison]
draft: false
---

Choose Tauri if you want a web frontend, a Rust backend and support for iOS or Android. Choose GPUI if you want to write a desktop interface in Rust without a webview. Both run on macOS, Windows and Linux.

## Architecture: system webview or native drawing

[Tauri](https://v2.tauri.app/start/) shows an HTML, CSS and JavaScript frontend in the operating system's webview. Rust code runs behind it, and the frontend calls that code through commands over an IPC bridge.

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. Its [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can break APIs. Rendering runs on Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

GPUI ships no webview, DOM or JavaScript runtime. Your Rust code describes elements and GPUI paints them in the same process as your state.

## GPUI and Tauri compared

| | GPUI 0.3.0 | Tauri 2 |
|---|---|---|
| Interface | Rust | HTML, CSS and JavaScript |
| Application logic | Rust, same process | Rust, called from the frontend over IPC |
| Rendering | GPUI's own renderer | WebView2, WKWebView or WebKitGTK |
| macOS, Windows, Linux | Yes | Yes |
| iOS and Android | iOS experimental | Yes |
| Browser | Yes, through WebAssembly | Reuse the frontend as a website |
| Components | gpui-kit or your own | Any web component library |
| Stability | Pre-1.0 | Stable 2.x; [version 3 is in alpha](https://github.com/tauri-apps/tauri/releases) |

## Calling Rust from the interface and IPC overhead

In Tauri, a command is a Rust function that JavaScript calls through `invoke`. Ordinary arguments and return values are [serialized as JSON](https://v2.tauri.app/develop/calling-rust/):

```rust
#[tauri::command]
async fn process_data(input: String) -> Result<String, String> {
    if input.is_empty() {
        return Err("input is empty".into());
    }
    Ok(format!("Processed: {}", input.to_uppercase()))
}
```

```javascript
import { invoke } from "@tauri-apps/api/core";

const result = await invoke("process_data", { input: "hello" });
```

Register the command with `tauri::generate_handler!` in the app builder. If a command returns `Vec<u8>` through JSON, Serde encodes every byte as a JSON number, which bloats payloads and slows parsing in JavaScript. For large buffers or streams, Tauri v2 provides `tauri::ipc::Channel`, `tauri::ipc::Response` and `tauri::ipc::Request` so raw bytes arrive as an `ArrayBuffer`.

GPUI skips the IPC step. The click handler updates Rust state directly and spawns background work when needed:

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
                        let input = this.input.clone();
                        cx.spawn(async move |this, cx| {
                            let processed = format!("Processed: {}", input.to_uppercase());
                            let _ = this.update(cx, |this, cx| {
                                this.output = processed;
                                cx.notify();
                            });
                        })
                        .detach();
                    })),
            )
            .child(self.output.clone())
    }
}
```

## Cross-platform reach and rendering consistency

Tauri runs on macOS, Windows, Linux, iOS and Android, using whatever browser engine the OS provides. Its [webview documentation](https://v2.tauri.app/reference/webview-versions/) covers the differences: WebView2 on Windows is Chromium-based and updates itself, macOS and iOS use WKWebView tied to OS updates, and Linux uses WebKitGTK. CSS layout, media codecs and fonts can behave differently across those three engines, so you need to test on each OS you ship.

GPUI runs the same layout engine and element tree across desktop platforms. Platform text systems still draw the glyphs on macOS and Windows, so font weight can look slightly different between them, but layout and custom drawing match. Mobile stops at experimental iOS support.

## App size, memory and performance

Tauri does not bundle a browser. Its docs say a [minimal app can be under 600 KB](https://v2.tauri.app/start/). Your frontend bundle, assets and Rust crates go on top of that, and runtime memory depends mostly on what the webview keeps in the DOM.

GPUI links its renderer into the binary. A stripped GPUI 0.2.2 counter was 3.7 MB in [MyGo's benchmark](https://mygo.run/benchmarks), so a minimal Tauri app can be smaller on disk.

Benchmarks on an empty window rarely predict how a real app feels. If you test both on your own machine, include total memory across the core and webview helper processes after loading real screens, frequent small state updates (where Tauri hits IPC unless batched or streamed over channels), scroll frame pacing on 10,000+ rows, and cold startup time. WebView2 and WebKitGTK startup varies a lot between machines and first-run states.

For a shared workload, [gui-bench](https://github.com/zortax/gui-bench) has the same dashboard built with gpui-kit and Tauri. How gpui-starter profiles frames is covered in the [performance guide](/docs/performance/).

## Developer experience and learning curve

Tauri splits the project across two toolchains: Cargo for Rust and a web bundler for the frontend. Web teams move fast on UI, use browser DevTools and HMR, and drop down to Rust for OS calls. The cost shows up at the boundary, where you keep types and error serialization in sync and debug across two runtimes.

Everything in GPUI lives under Cargo and rust-analyzer, so one compiler checks state, commands and views together. Debug builds include an element inspector under the `inspector` feature. Rust's ownership rules and GPUI's [entity system](/blog/state-management-gpui-entities/) take longer to pick up if your team is new to Rust, and full rebuilds lag behind web HMR unless you enable `hot-reload` with `dx serve --hot-patch`.

## Ecosystem and maturity

Tauri 2 is stable and gives you npm plus [official plugins](https://v2.tauri.app/plugin/) for auto-updates, deep links, SQL, dialogs, notifications and filesystem access. If you need a date picker, rich-text editor or chart library tomorrow, one already exists on npm.

Core GPUI gives you windows, layout, input and painting, with very few ready-made widgets. Apps usually pull in [gpui-kit](https://github.com/longbridge/gpui-kit) for buttons, tables, dialogs, charts and inputs, and standard crates like `rusqlite`, `reqwest` and `tray-icon` for everything outside the UI. Pre-1.0 churn is still part of using GPUI.

## When to choose Tauri

- You already have a web frontend or a web team.
- You need iOS or Android alongside desktop.
- You want npm component libraries and a stable plugin ecosystem.
- You prefer a stable 2.x major version over pre-1.0 APIs.

## When to choose GPUI

- You want one language and one process for the interface and the logic.
- The app needs custom drawing, large lists, rapid updates or editor-like text.
- You want to avoid differences between WebView2, WKWebView and WebKitGTK.
- You can handle breaking changes before version 1.0.

For the three-way comparison, see [Electron vs Tauri vs GPUI](/blog/electron-vs-tauri-vs-gpui/) and [GPUI vs Electron](/blog/gpui-vs-electron-rust-desktop/).

For Tauri, start with its [project creation guide](https://v2.tauri.app/start/create-project/). For GPUI, [gpui-starter](https://github.com/freeoxide/gpui-starter) includes navigation, themes, translations, forms and SQLite. Read [getting started](/docs/getting-started/), then the [architecture](/docs/architecture/). Other native Rust options are in [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/) and the [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/).
