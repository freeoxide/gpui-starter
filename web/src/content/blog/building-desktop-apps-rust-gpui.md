---
title: "Why use Rust and GPUI for desktop apps?"
description: "What Rust and GPUI offer desktop apps, how they differ from Electron and Tauri, what the rendering model looks like, and when another stack is a better fit."
date: 2026-05-05
updated: 2026-12-22
tags: [Rust, desktop, architecture]
draft: false
---

Rust and GPUI fit desktop apps that need a custom, responsive interface and can be written entirely in Rust. The app draws its own UI on the GPU, with no browser engine or JavaScript runtime. In exchange you take on a pre-1.0 framework, a smaller ecosystem and Rust's learning curve.

## How GPUI differs from Electron and Tauri

| | Electron | Tauri | GPUI |
|---|---|---|---|
| UI language | HTML, CSS, JavaScript | HTML, CSS, JavaScript | Rust |
| Browser engine | [Embeds Chromium and Node.js](https://www.electronjs.org/docs/latest/) | [System webview](https://v2.tauri.app/reference/webview-versions/) | None |
| Application code | JavaScript in main and renderer processes | Rust backend, web frontend | One Rust program |

Electron gives you the same Chromium version on every platform. The cost is shipping it with each app, and [each window runs in its own renderer process](https://www.electronjs.org/docs/latest/tutorial/process-model).

Tauri uses WebView2 on Windows, WKWebView on macOS and WebKitGTK on Linux. That avoids bundling an engine, but your frontend has to work in more than one.

GPUI has neither cost, and it cannot reuse a web frontend or npm UI packages. Measure memory, startup and binary size with your own app, because they depend on its content. For more detail, read [GPUI vs Electron](/blog/gpui-vs-electron-rust-desktop/) and [GPUI vs Tauri](/blog/gpui-vs-tauri-framework/).

## How GPUI renders

GPUI draws with [Metal, Direct3D 11 or wgpu](https://github.com/zed-industries/gpui), depending on the platform. A view is a Rust struct whose `render` method returns a tree of elements built from its current state. Each element goes through three phases, which are methods on GPUI's `Element` trait:

1. **`request_layout`** asks the Taffy layout engine for a size and position, using rules such as flexbox.
2. **`prepaint`** receives the final bounds and registers hitboxes for input.
3. **`paint`** adds quads, text and other primitives to the scene and attaches event handlers.

When state changes, you call `cx.notify()` and GPUI renders again. There is no virtual DOM to diff. State lives in entities that persist between frames, while elements are temporary descriptions. A view can also opt into caching with `Entity::cached`, which reuses its subtree until the entity is notified.

Most apps use `div()` and ready-made components and never implement `Element`. It is there for a code editor, a canvas or a chart that needs its own layout and painting. The [rendering pipeline post](/blog/gpui-rendering-pipeline-deep-dive/) covers it in depth.

## What Rust adds

**Compile-time checks.** Safe Rust has no null references, and it rules out use-after-free and [data races](https://doc.rust-lang.org/nomicon/races.html). It does not rule out deadlocks, panics, logic errors or [memory leaks](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html), and dependencies can contain `unsafe` code.

**Explicit failure.** A function that can fail returns a `Result`, so the caller has to deal with it:

```rust
fn load_config(path: &Path) -> Result<Config, AppError> {
    let raw = fs::read_to_string(path).map_err(AppError::Io)?;
    toml::from_str(&raw).map_err(AppError::Parse)
}
```

**No garbage collector.** There are no collector pauses during a drag or a keystroke. Slow work on the main thread still blocks the UI.

**Exhaustive matching.** When routes or commands are enums, adding a variant produces a compile error in every `match` that lacks it. gpui-starter uses this for [page routing](/docs/routing/).

## When to choose something else

- **You have a web app to ship on the desktop.** Tauri or Electron can reuse it.
- **You need a stable framework API.** GPUI is pre-1.0, and its [releases can include breaking changes](https://github.com/zed-industries/gpui).
- **You need a large choice of UI libraries.** The web ecosystem is far bigger.
- **You need native platform controls.** GPUI draws its own.
- **You want the shortest path to a debug tool.** Try [egui](/blog/gpui-vs-egui-vs-iced/).

GPUI's main production evidence is [Zed](https://zed.dev), a code editor built on it. That shows it can handle a demanding text interface. It does not show that it suits every app.

## What gpui-starter provides

GPUI is a UI framework, so it leaves settings, storage and app structure to you. [gpui-starter](/docs/getting-started/) supplies them:

- **Default build:** nine pages, 24 theme files, English and Simplified Chinese, forms, a command palette, notifications, SQLite storage, OS keyring access, undo and redo, crash reports and single-instance handling.
- **Opt-in features:** `platform-pack` for a macOS and Windows tray icon, `updater` for signed update checks, and modules such as canvas, audio and wgpu.

To try it, follow the [getting started guide](/docs/getting-started/), or [write a GPUI Hello World](/blog/getting-started-with-gpui/) first.
