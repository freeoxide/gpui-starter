---
title: "Electron vs Tauri 2 vs GPUI 0.3: process, webview or GPU"
description: "Compare Electron, Tauri 2 and GPUI 0.3 on process model, IPC, bundle size, security defaults, platform engines and code examples."
date: 2026-06-05
updated: 2026-12-28
tags: [Electron, Tauri, GPUI]
draft: false
---

Choose Electron for one browser engine on every platform and the full Node.js ecosystem. Choose Tauri to keep a web UI without shipping a browser. Choose GPUI for a desktop interface written entirely in Rust, with no HTML, CSS or JavaScript.

| | Electron | Tauri 2 | GPUI 0.3 |
|---|---|---|---|
| UI code | HTML, CSS, JavaScript | HTML, CSS, JavaScript | Rust |
| Backend | Node.js | Rust | Rust, same process |
| Process model / IPC | Main + renderer (IPC) | Rust core + webview (IPC) | Single Rust process (no IPC) |
| Bundle impact | Ships Chromium | Uses system webview | No webview |
| Renderer | Bundled Chromium | System webview | Metal, Direct3D 11, wgpu |
| Desktop platforms | Windows, macOS, Linux | Windows, macOS, Linux | Windows, macOS, Linux |
| Mobile | No | iOS, Android | iOS experimental |
| API stability | Stable, frequent majors | Stable 2.x | Pre-1.0 |

## Three architectures

**Electron** has a [main process running Node.js and a renderer process for each window](https://www.electronjs.org/docs/latest/tutorial/process-model). They communicate over IPC.

**Tauri** has a [Rust core process and webview processes](https://v2.tauri.app/concept/process-model/). The webview is WebView2 on Windows, WKWebView on macOS and WebKitGTK on Linux.

**GPUI** has no webview. Your views and application logic are Rust in one process, so there is no IPC bridge between them.

## Electron: one engine and the npm ecosystem

Every user gets the Chromium version you tested. [VS Code, Slack, Discord, Notion and Figma](https://www.electronjs.org/) are built with it.

```javascript
const { app, BrowserWindow } = require('electron');

app.whenReady().then(() => {
  const win = new BrowserWindow({ width: 800, height: 600 });
  win.loadFile('index.html');
});
```

The cost is bundle size: each app carries its own browser. Current versions have safer defaults than older guides suggest. [Context isolation has been on since Electron 12 and renderer sandboxing since Electron 20](https://www.electronjs.org/docs/latest/tutorial/security).

**Pick Electron when** your team knows web technology, you depend on npm or Node native modules, or rendering must match on every platform.

## Tauri: web UI with a Rust backend

The frontend calls Rust functions through IPC:

```rust
#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
```

```javascript
import { invoke } from '@tauri-apps/api/core';

const version = await invoke('app_version');
```

[Capabilities](https://v2.tauri.app/security/capabilities/) control which windows can use core and plugin APIs. Commands you register yourself are callable from every window by default; restrict them with `AppManifest::commands` in `build.rs`.

You will test against several browser engines. Published tests show a much smaller bundle than Electron, while memory and startup differences vary. The figures are in [Tauri vs Electron performance](/blog/tauri-vs-electron-performance/).

**Pick Tauri when** you want to keep a web frontend, ship a smaller bundle or share code with mobile.

## GPUI: an all-Rust interface

A view is a Rust struct that implements `Render`. This is a complete counter component for GPUI 0.3:

```rust
use gpui::{Context, IntoElement, Render, Window, div, prelude::*};

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_2()
            .child(format!("Count: {}", self.count))
            .child(
                div()
                    .id("increment")
                    .cursor_pointer()
                    .child("Increment")
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
    }
}
```

`.id()` is required before `.on_click()`, and `cx.notify()` requests the redraw. GPUI lays elements out with Taffy (flexbox and grid) and paints them on the GPU.

[GPUI's README](https://docs.rs/crate/gpui/0.3.0) lists macOS, Windows, Linux and the browser as supported, with experimental iOS support. [Zed for Windows](https://zed.dev/blog/zed-for-windows-is-here) uses the Direct3D 11 renderer. The API is pre-1.0, so expect breaking changes, and expect to build some components yourself.

We know of no controlled benchmark that runs the same app in all three frameworks, so this page gives no GPUI size or memory figures. Measure a prototype.

**Pick GPUI when** your team writes Rust and the app needs custom rendering, such as an editor or a data-heavy tool.

## Which should you choose?

- **An existing web app or a web team:** Tauri, or Electron if you need Chromium everywhere.
- **Desktop and mobile:** Tauri.
- **An all-Rust desktop tool with custom rendering:** GPUI.
- **A long list of ready-made UI widgets:** Electron or Tauri.

If none of these fits, see the wider [Rust GUI framework comparison](/blog/rust-gui-frameworks-comparison-2026/) or [Electron alternatives](/blog/electron-alternatives-2026/). For head-to-head deep dives, read [GPUI vs Tauri](/blog/gpui-vs-tauri-framework/) and [GPUI vs Electron](/blog/gpui-vs-electron-rust-desktop/). If your team is considering Go or React with native controls, see [GPUI vs MyGo](/blog/gpui-vs-mygo/) and [GPUI vs One (OneFramework)](/blog/gpui-vs-oneframework/). For a plan to leave Electron, read [migrating from Electron to Rust](/blog/migrating-electron-to-rust/).

## Start a GPUI project

[GPUI Starter](https://github.com/freeoxide/gpui-starter) is a template for GPUI desktop apps. Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install gpui-starter --locked
gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [project generator reference](/docs/cli/).
