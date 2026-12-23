---
title: "GPUI vs Electron: Rust or JavaScript for desktop apps"
description: "GPUI draws a native Rust interface; Electron ships Chromium and Node.js. Compare architecture, download size, platforms, tooling and when to pick each one."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, Electron, comparison]
draft: false
---

Choose Electron if your team builds with web technology, needs npm packages, or must render web content. Choose GPUI if your team writes Rust and wants a native interface without a bundled browser. Both support macOS, Windows and Linux.

## Architecture: Chromium or a Rust renderer

[Electron](https://www.electronjs.org/docs/latest/) embeds Chromium and Node.js in your app. It [inherits Chromium's multi-process model](https://www.electronjs.org/docs/latest/tutorial/process-model): one main process manages the app, and renderer processes display web pages. You write the interface in HTML, CSS and JavaScript. [Apps built with it](https://www.electronjs.org/) include VS Code, Slack, Discord and Figma.

GPUI is the Apache-2.0 Rust UI framework behind the Zed editor and Delta. Version [0.3.0](https://crates.io/crates/gpui) reached crates.io on December 9, 2026. The [README](https://github.com/zed-industries/gpui/blob/main/README.md) lists macOS, Windows, Linux and WebAssembly, with experimental iOS support, and warns that pre-1.0 releases can include breaking API changes. It draws through Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and the web.

A GPUI app has no DOM, CSS engine or JavaScript runtime. Your Rust code builds a tree of elements, and GPUI lays it out and draws it.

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
                    .label("Add one")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

Calling `cx.notify()` tells GPUI that the state changed, and the view renders again. GPUI does not diff a virtual DOM.

## Download size and memory

Every Electron app carries its runtime. The compressed prebuilt files for [Electron 45.8.2](https://github.com/electron/electron/releases/tag/v45.8.2), before any app code, are:

| Platform | Compressed Electron runtime |
|---|---|
| macOS, Apple silicon | 121 MB |
| Linux x64 | 124 MB |
| Windows x64 | 159 MB |

A GPUI app is a compiled executable. In [MyGo's published benchmark](https://mygo.run/benchmarks), a stripped GPUI 0.2.2 counter was 3.7 MB, started in 148 ms and used 33.9 MB of memory at rest on an Apple M5. A [larger gpui-kit dashboard](https://github.com/egoist/mygo/blob/main/benchmarks/dashboard.json) from the same project was 19.7 MB.

These figures show the size of each runtime, not a controlled comparison. I found no primary-source benchmark running the same app in Electron and current GPUI, so measure memory and startup with your own app.

## Platform support

| | GPUI 0.3.0 | Electron |
|---|---|---|
| macOS, Windows, Linux | Yes | Yes |
| Browser | Yes, through WebAssembly | Share web code with a website |
| Mobile | iOS experimental | No |
| Language | Rust | JavaScript or TypeScript |
| License | Apache-2.0 | MIT |

## Development and debugging

Electron uses the web toolchain. Chromium DevTools inspects the interface, and frameworks such as React, Vue and Svelte work as they do in a browser.

GPUI uses Cargo and rust-analyzer. It includes an element inspector in debug builds or with the `inspector` feature. The `hot-reload` feature applies code changes when you run the app with `dx serve --hot-patch`. Rust's ownership rules and GPUI's [entity system](/blog/state-management-gpui-entities/) take time to learn.

## Components and native features

Electron includes APIs for menus, the tray, notifications and [updates](https://www.electronjs.org/docs/latest/tutorial/updates). npm supplies interface components.

GPUI's core supplies elements, windows, menus and input. [gpui-kit](https://github.com/longbridge/gpui-kit) adds buttons, tables, dialogs, charts and an editor. Other needs come from Rust crates, such as `tray-icon` for a tray and `rusqlite` for SQLite.

## When to choose Electron

- The team already writes JavaScript or TypeScript.
- The app shares most of its code with a website.
- The product displays web pages or relies on browser features.
- A mature plugin and packaging ecosystem matters more than download size.

## When to choose GPUI

- The team writes Rust, or most of the app's logic is in Rust.
- Download size matters.
- The app is an editor, dashboard or developer tool with custom drawing.
- You can handle breaking changes before version 1.0.

[Tauri](/blog/gpui-vs-tauri-framework/) sits between the two, with a web interface, a Rust backend and the system webview.

## Try GPUI

[gpui-starter](https://github.com/freeoxide/gpui-starter) is a source template with navigation, 24 theme files, English and Chinese text, form validation, a command launcher and SQLite. Follow [getting started](/docs/getting-started/) for the required Rust toolchain and system packages. To move an existing app, read [migrating from Electron to Rust](/blog/migrating-electron-to-rust/).
