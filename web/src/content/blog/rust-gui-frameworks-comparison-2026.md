---
title: "Rust GUI frameworks in 2026: 8 options compared"
description: "GPUI, Tauri, egui, iced, Slint, Dioxus, Xilem and Vizia compared by UI model, renderer, platforms, license and maturity, with a pick for each use case."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, GUI, comparison]
draft: false
---

For most Rust apps the choice is Tauri or Dioxus for a web-style UI, egui for internal tools, iced for an Elm-style app, Slint for embedded devices, or GPUI for a custom-rendered desktop app. Xilem is still experimental, and Vizia is a smaller declarative option.

Versions below were current on 22 December 2026.

| Framework | Version | UI model | Renderer | Targets |
|---|---|---|---|---|
| [egui](https://github.com/emilk/egui) | 0.38.1 | Immediate mode | wgpu by default, or glow | Desktop, web, Android |
| [iced](https://github.com/iced-rs/iced) | 0.14.0 | Elm architecture | wgpu, tiny-skia fallback | Desktop, web |
| [GPUI](https://docs.rs/crate/gpui/0.3.0) | 0.3.0 | Entities and views | Metal, Direct3D 11, wgpu | Desktop, web; iOS experimental |
| [Tauri](https://v2.tauri.app/start/) | 2.x | Web frontend | System webview | Desktop, iOS, Android |
| [Slint](https://github.com/slint-ui/slint) | 1.19.1 | `.slint` markup | FemtoVG, Skia, software, Qt | Desktop, mobile, web, embedded |
| [Dioxus](https://github.com/DioxusLabs/dioxus) | 0.7.12 | React-style components | Webview; wgpu experimental | Desktop, web, mobile |
| [Xilem](https://github.com/linebender/xilem) | 0.5.0 | Reactive view tree | Vello on wgpu | Desktop, web |
| [Vizia](https://github.com/vizia/vizia) | 0.5.0 | Declarative, signals | Skia | Desktop, audio plugins |

Bindings to Qt and GTK are out of scope. For Qt, see [Rust vs C++ for GUI development](/blog/rust-vs-cpp-gui-development/).

## egui: immediate mode for tools

You describe the interface again on each repaint and read input from the return value:

```rust
ui.horizontal(|ui| {
    ui.label("Filter:");
    ui.text_edit_singleline(&mut filter);
    if ui.button("Apply").clicked() {
        apply_filter(&filter);
    }
});
```

There is little to learn before you have a working tool. The [README](https://github.com/emilk/egui) says that immediate mode makes layout harder and that a native look is not a goal. The [`egui_taffy`](https://docs.rs/egui_taffy/latest/egui_taffy/) crate adds flexbox and grid.

**Best for:** debug overlays, internal tools, game editors and prototypes.

## iced: the Elm architecture

Widgets emit messages, an update function changes state, and a view function describes the UI:

```rust
fn update(count: &mut u64, message: Message) {
    match message {
        Message::Increment => *count += 1,
    }
}

fn view(count: &u64) -> iced::Element<'_, Message> {
    column![
        text(count.to_string()),
        button("Increment").on_press(Message::Increment),
    ]
    .into()
}
```

[Version 0.14](https://docs.rs/crate/iced/latest/source/CHANGELOG.md) added reactive rendering, time-travel debugging, hot reloading and headless testing. The project still calls itself experimental.

**Best for:** apps where you want every state change to pass through one testable function.

## GPUI: the framework behind Zed

State lives in entities, and views build element trees in Rust with Tailwind-like style methods:

```rust
impl Render for Status {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .p_4()
            .gap_2()
            .child(div().text_sm().text_color(rgb(0x888888)).child("Status"))
            .child(self.message.clone())
    }
}
```

GPUI runs on macOS, Windows, Linux and the web. It moved to [its own repository](https://zed.dev/blog/gpui-own-repository) in December 2026 under Apache-2.0. It is pre-1.0 and releases can break your code. Core GPUI has few ready-made widgets, so most apps add a component crate such as gpui-component.

**Best for:** editors, data-heavy desktop apps and custom interfaces.

## Tauri: web frontend, Rust backend

You write the UI with any web framework and expose Rust functions as commands:

```rust
#[tauri::command]
fn word_count(text: String) -> usize {
    text.split_whitespace().count()
}
```

Tauri has official plugins and mobile targets. The UI runs in WebView2, WKWebView or WebKitGTK, so test on each platform. Measurements are in [Tauri vs Electron performance](/blog/tauri-vs-electron-performance/).

**Best for:** teams with web skills and apps that also need mobile.

## Slint: markup for desktop and embedded

Slint compiles its own markup language and connects it to Rust, C++, JavaScript or Python:

```slint
import { Button, LineEdit, VerticalBox } from "std-widgets.slint";

export component AppWindow inherits Window {
    in-out property <string> name;
    callback greet;

    VerticalBox {
        LineEdit { text <=> root.name; }
        Button {
            text: "Greet";
            clicked => { root.greet(); }
        }
    }
}
```

It has a live preview and supports microcontrollers. You can use it under GPLv3, a [royalty-free license](https://slint.dev/pricing) for proprietary desktop, mobile and web apps that credit Slint, or a commercial license. The royalty-free option excludes embedded systems.

**Best for:** device interfaces and teams that want UI markup separate from Rust.

## Dioxus: React-style components

```rust
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    let mut count = use_signal(|| 0);

    rsx! {
        h1 { "Counter: {count}" }
        button { onclick: move |_| count += 1, "Increment" }
    }
}
```

Dioxus also targets the web and full-stack apps. On desktop it renders in a webview by default. Version 0.7 introduced a [native renderer](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.0) built on wgpu, which the README describes as experimental.

**Best for:** React developers who want to write the frontend in Rust.

## Xilem: experimental

Xilem comes from the Linebender project, which previously built Druid. It is a reactive layer over the Masonry widget toolkit, and its README calls it experimental.

**Best for:** following or contributing to Rust GUI research.

## Vizia: declarative with CSS styling

Vizia draws with Skia and runs on Windows, macOS and Linux. A separate backend supports audio plugin windows. [Version 0.4](https://github.com/vizia/vizia/releases) replaced its lens-based data binding with signals, so older tutorials no longer match.

**Best for:** audio plugins, and desktop apps that suit its CSS-based styling.

## Which Rust GUI framework should you choose?

- **You have a web frontend or web team:** Tauri.
- **You need an internal tool soon:** egui.
- **You want strict, testable state updates:** iced. See [GPUI vs iced](/blog/gpui-vs-iced-elm-architecture/).
- **You target embedded hardware:** Slint. See [GPUI vs Slint](/blog/gpui-vs-slint-rust-gui/).
- **You think in React components:** Dioxus.
- **You are building a custom desktop app in Rust:** GPUI. See [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/).

Build your hardest screen first, usually a large table, a text editor or a complex form. It will expose missing widgets sooner than a counter will.

## Start with GPUI

[GPUI Starter](https://github.com/freeoxide/gpui-starter) is a template for GPUI apps. Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
