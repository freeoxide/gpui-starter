---
title: "Rust desktop development in 2026: a beginner's guide"
description: "How to start building desktop apps in Rust in 2026: the toolchain, choosing between Tauri, GPUI, egui and Iced, project structure, and common mistakes."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, desktop, beginner]
draft: false
---

To build a desktop app in Rust, install the toolchain with rustup, install your platform's native build tools, and pick a UI framework. Choose Tauri if you want a web frontend, GPUI for a custom GPU-drawn interface, egui for quick tools, and Iced if you like the Elm architecture. This guide covers that choice and what to do after it.

## Why Rust for desktop apps

- **Memory safety without a garbage collector.** Safe Rust prevents use-after-free and [data races](https://doc.rust-lang.org/nomicon/races.html) at compile time. It does not prevent deadlocks, logic errors or [memory leaks](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html).
- **No collector pauses.** Memory is freed at points set by ownership. You can still drop frames by doing slow work on the UI thread.
- **One build tool.** Cargo handles dependencies, builds and tests. Installers, signing and system libraries still need platform tools.

## Set up your environment

On macOS and Linux, install Rust with rustup. On Windows, use the installer from [rustup.rs](https://rustup.rs/).

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then check the toolchain:

```bash
cargo new hello-desktop
cd hello-desktop
cargo run
```

This prints `Hello, world!`. For editor support, use rust-analyzer or RustRover.

Desktop frameworks also need native packages. Tauri lists its [prerequisites](https://v2.tauri.app/start/prerequisites/) per platform, including WebKitGTK on Linux. GPUI needs [full Xcode on macOS](https://gpui.rs/docs/platforms/macos/), the [MSVC tools on Windows](https://gpui.rs/docs/platforms/windows/), and [Wayland, X11 and Vulkan packages on Linux](https://gpui.rs/docs/platforms/linux/).

## Choose a framework

| Framework | How you write UI | How it draws | Consider it when |
|---|---|---|---|
| [Tauri](https://v2.tauri.app/) | HTML, CSS and JavaScript, with a Rust backend | The [system webview](https://v2.tauri.app/reference/webview-versions/): WebView2, WKWebView or WebKitGTK | You have web skills or an existing web frontend |
| [GPUI](https://github.com/zed-industries/gpui) | Rust structs and Tailwind-style methods | Metal, Direct3D 11 or wgpu | You want one Rust codebase and a custom interface |
| [egui](https://github.com/emilk/egui) | Rust, immediate mode | Textured triangles, through a host integration | You need a debug panel or an internal tool |
| [Iced](https://github.com/iced-rs/iced) | Rust, with state, messages, update and view | Its own renderer | You want the Elm architecture |

GPUI runs on macOS, Windows and Linux. It is pre-1.0, and [releases can include breaking API changes](https://github.com/zed-industries/gpui). egui's README also warns of breaking changes and lists a native look as a non-goal.

For a longer comparison, read [Rust GUI frameworks compared](/blog/rust-gui-frameworks-comparison-2026/).

## Build a first app

Start with one window, one piece of state and one button. That covers the framework's event loop, state and redraw model. For GPUI, the [Hello World tutorial](/blog/getting-started-with-gpui/) goes from `cargo new` to a click counter and an async task.

To start from a working application instead, generate one from gpui-starter. It needs the nightly toolchain named in the [getting started guide](/docs/getting-started/):

```bash
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app --preset minimal
```

The `minimal` preset has four pages. The default, `standard`, has nine and adds forms, sign-in, notifications, diagnostics, queries and SQLite storage. See the [CLI documentation](/docs/cli/).

## Structure the project

Separate the code that draws from the code that does the work. gpui-starter uses these layers, and a test stops lower ones from importing higher ones:

```tree
src/
  platform/    # OS access: paths, shortcuts, IPC, single instance
  state/       # Saved settings and their migrations
  services/    # Work with no page of its own: theme, auth, notifications
  features/    # Pages and the command palette
  shell/       # Window frame: routes, menus, title bar, tray
  app/         # Startup order and window creation
```

A small app does not need this many directories. Split a module out when a second screen needs the same code. The [project structure post](/blog/rust-desktop-project-structure/) goes further.

## Common beginner mistakes

**Blocking the UI thread.** Synchronous file, network or database calls in an event handler freeze the window. Run them in the background and send the result back. See [async patterns](/blog/rust-desktop-async-patterns/).

**Doing expensive work while rendering.** Compute derived data when its input changes, then store it. Measure a release build before optimizing, because debug builds can be much slower. See [performance profiling](/blog/rust-desktop-performance-profiling/).

**Adding global state too early.** Keep state in the view that uses it. Make it global only when separate parts of the app share it, as they do with a theme or settings. See [state management in GPUI](/blog/state-management-gpui-entities/).

**Leaving packaging to the end.** macOS notifications need an app bundle, for example, so they behave differently under plain `cargo run`. Build a packaged version early on each platform you support. See [app distribution](/blog/rust-desktop-app-distribution/).
