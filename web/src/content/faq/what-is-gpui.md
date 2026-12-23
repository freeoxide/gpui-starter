---
question: "What is GPUI and how does it work?"
description: "GPUI is the GPU-accelerated Rust UI framework from the creators of Zed. It lays out elements with Taffy and draws with Metal, DirectX 11 or wgpu."
category: "Getting Started"
order: 1
---

GPUI is a GPU-accelerated UI framework for Rust from the creators of the [Zed](https://zed.dev) editor. It draws the interface on the GPU, using Metal on macOS, DirectX 11 on Windows, and wgpu on Linux and in the browser. gpui-starter is built on GPUI 0.3.0, pinned in the root `Cargo.toml`.

## How it works

Each frame lays out the element tree with [Taffy](https://github.com/DioxusLabs/taffy), a layout engine that implements Flexbox, and then paints it to the GPU.

Your `render()` method returns elements built from state. To change the screen, update state through an entity and call `cx.notify()`. The view that owns the entity re-renders. Accessibility goes through [AccessKit](https://accesskit.dev/).

State is held in `Entity<T>` handles. The starter keeps its auth controller as an `Entity<AuthController>` in `src/services/auth.rs`. [Entity system explained](/blog/gpui-entity-system-explained/) walks through the API with code. For the state and ownership rules this starter follows, see [Architecture](/docs/architecture/).

## What the starter adds

- Three presets: `minimal` (4 pages), `standard` (9 pages, the default) and `full` (25 pages).
- 24 themes in `themes/`.
- English and Chinese (`zh-CN`) locales in `locales/`, loaded with rust-i18n.
- Form validation behind the `form` feature, enabled in the standard preset.
- A command palette in the core layer.
- A tokio runtime next to GPUI for network and IO work (`src/services/tokio_runtime.rs`).

Start with [Getting started](/docs/getting-started/). For what the starter includes, read [why gpui-starter](/faq/why-gpui-starter/). To compare GPUI with other options, see [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/) and [Electron vs Tauri vs GPUI](/blog/electron-vs-tauri-vs-gpui/).
