---
title: "GPUI vs egui vs iced: Rust GUI frameworks compared"
description: "GPUI, egui and iced compared by state model, layout, redraw behavior, platforms and widgets, with current code examples and advice on choosing one."
date: 2026-05-29
updated: 2026-12-22
tags: [Rust, GPUI, egui, iced, comparison]
draft: false
---

Use egui for tools and debug panels, iced when you want all state changes in one update function, and GPUI for a larger desktop app with custom layout and long-lived state. All three are Rust-native, draw their own widgets and are still pre-1.0.

| | egui 0.38 | iced 0.14 | GPUI 0.3 |
|---|---|---|---|
| UI model | Immediate mode | Elm architecture | Entities and views |
| State | Your own structs | One state type, changed by messages | `Entity<T>` handles |
| Layout | Rows, columns, grids | Rows, columns, containers | Flexbox and CSS grid (Taffy) |
| Renderer | wgpu or glow | wgpu or tiny-skia | Metal, Direct3D 11, wgpu |
| Platforms | Desktop, web, Android | Desktop, web | Desktop, web; iOS experimental |
| Built-in widgets | Yes | Yes | Few; add a component crate |
| License | MIT or Apache-2.0 | MIT | Apache-2.0 |

## egui: immediate mode

egui runs your UI code on every repaint. Widgets return a response, and you mutate your own data directly:

```rust
impl eframe::App for Settings {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Settings");
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut self.name);
            });
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=100.0).text("Volume"));
            if ui.button("Save").clicked() {
                self.save();
            }
        });
    }
}
```

This is the [current eframe signature](https://docs.rs/eframe/latest/eframe/trait.App.html). Older tutorials use an `update` method that receives a `Context`.

Two limits follow from the design, both described in [egui's README](https://github.com/emilk/egui). A container's size is not known until its contents have been laid out, which makes some layouts awkward. Everything is laid out again on each repaint, so very large scroll areas can be slow. The README puts typical cost at 1 to 2 ms per frame. The [`egui_taffy`](https://docs.rs/egui_taffy/latest/egui_taffy/) crate adds flexbox and grid.

## iced: the Elm architecture

Widgets emit messages, `update` applies them to the state, and `view` describes the result:

```rust
use iced::widget::{button, column, text};

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

fn update(value: &mut i64, message: Message) {
    match message {
        Message::Increment => *value += 1,
        Message::Decrement => *value -= 1,
    }
}

fn view(value: &i64) -> iced::Element<'_, Message> {
    column![
        button("Increment").on_press(Message::Increment),
        text(value.to_string()).size(50),
        button("Decrement").on_press(Message::Decrement),
    ]
    .into()
}
```

You can test `update` without a window. [Version 0.14](https://docs.rs/crate/iced/latest/source/CHANGELOG.md) added reactive rendering, a time-travel debugger and headless testing. The cost is a message variant for each interaction, which adds up in form-heavy apps. The project still describes itself as experimental.

## GPUI: entities and views

GPUI keeps state in entities and rebuilds the element tree from it. After changing state, you call `cx.notify()`:

```rust
use gpui::{Context, IntoElement, Render, Window, div, prelude::*};

struct Counter {
    count: usize,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_2()
            .p_4()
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

GPUI powers the [Zed](https://zed.dev) editor. Styling uses chained methods that resemble Tailwind classes. Core GPUI has no button or text field, so most apps add a library such as [gpui-component](https://docs.rs/crate/gpui-component/1.0.0). Its [README](https://docs.rs/crate/gpui/0.3.0) warns that releases can include breaking changes.

## Is GPUI retained mode?

Only partly. State persists in entities, but [the element tree is dropped and rebuilt for each frame that GPUI draws](https://docs.rs/gpui/0.3.0/gpui/trait.Element.html). There is no virtual DOM diff.

Two things limit the work. GPUI draws again when something calls for it, such as `cx.notify()`. A view embedded with `.cached(style)` also reuses its previous output until its entity is notified. Caching is opt-in, and the view needs a size that does not depend on its contents.

egui also sleeps between repaints when nothing is happening. The practical difference is what happens during a repaint: egui runs all your visible UI code, while GPUI can skip cached views.

## Performance

We found no controlled benchmark of the same app in all three, so treat general speed rankings with suspicion. All three can render on the GPU. Test your own worst case, and use list virtualization for long lists: `ScrollArea::show_rows` in egui and `uniform_list` in GPUI.

## Which one should you pick?

- **egui:** game tools, debug overlays, scientific utilities, or a tool you need this week.
- **iced:** apps where predictable state changes and unit tests matter most. [GPUI vs iced](/blog/gpui-vs-iced-elm-architecture/) goes deeper on state.
- **GPUI:** editors, multi-page desktop apps and interfaces with custom styling, if you can accept a pre-1.0 API.

GPUI Starter uses GPUI because it is a multi-page desktop app with long-lived state and themes. For Tauri, Slint, Dioxus and others, see the [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/).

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
