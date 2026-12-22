---
title: "GPUI vs iced: entities vs the Elm architecture"
description: "How GPUI entities and the iced Elm architecture handle state, updates, async work and tests, with the same counter written in both frameworks."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, iced, comparison]
draft: false
---

iced sends every state change through one update function as a message. GPUI lets event handlers change an entity directly and then call `cx.notify()`. iced makes changes easier to trace and test; GPUI keeps behaviour next to the UI that triggers it.

This post covers state and structure only. For platforms, layout and widgets, see [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/).

## The Elm architecture in iced

An iced app has state, messages, an update function and a view function. This counter targets iced 0.14:

```rust
use iced::widget::{button, column, text};

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Decrement,
}

fn update(count: &mut u64, message: Message) {
    match message {
        Message::Increment => *count += 1,
        Message::Decrement => *count = count.saturating_sub(1),
    }
}

fn view(count: &u64) -> iced::Element<'_, Message> {
    column![
        button("+").on_press(Message::Increment),
        text(count.to_string()).size(40),
        button("-").on_press(Message::Decrement),
    ]
    .into()
}

fn main() -> iced::Result {
    iced::application(u64::default, update, view).run()
}
```

The view takes a shared reference, so it cannot modify state. In 0.14, [`iced::application`](https://docs.rs/iced/latest/iced/fn.application.html) takes a function that creates the initial state as its first argument. Older tutorials pass a title there.

## Entities in GPUI

GPUI stores state in entities. Handlers created with `cx.listener` get mutable access to the entity. The same counter in GPUI 0.3:

```rust
use gpui::{App, Context, IntoElement, Render, Window, WindowOptions, div, prelude::*};
use gpui_platform::application;

struct Counter {
    count: u64,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_2()
            .child(
                div()
                    .id("increment")
                    .child("+")
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count += 1;
                        cx.notify();
                    })),
            )
            .child(self.count.to_string())
            .child(
                div()
                    .id("decrement")
                    .child("-")
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count = this.count.saturating_sub(1);
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|_cx| Counter { count: 0 })
        })
        .detach_and_log_err(cx);
    });
}
```

There is no message type and no central dispatch. If you forget `cx.notify()`, the field changes but the window does not redraw.

## Testing and debugging

An iced update function is ordinary Rust, so a unit test needs no framework:

```rust
#[test]
fn increment() {
    let mut count = 0;
    update(&mut count, Message::Increment);
    assert_eq!(count, 1);
}
```

In GPUI, code that takes a `Context` needs a test app, which `#[gpui::test]` and `TestAppContext` provide. You can avoid that by moving logic into plain methods that do not take a context. The [testing guide](/docs/testing/) shows both.

Messages also give iced one place to log changes. [Version 0.14](https://docs.rs/crate/iced/latest/source/CHANGELOG.md) includes a time-travel debugger. In GPUI, any code with an entity handle and a context can change state, so tracing a change means finding its callers.

## Async work

In iced, `update` can return a `Task` whose result arrives as another message. In GPUI, you spawn a future and update the entity when it finishes:

```rust
fn load(&mut self, cx: &mut Context<Self>) {
    let work = cx.background_spawn(async { expensive_count() });
    cx.spawn(async move |this, cx| {
        let count = work.await;
        this.update(cx, |this, cx| {
            this.count = count;
            cx.notify();
        })
        .ok();
    })
    .detach();
}
```

`this` is a weak handle. If the entity was released while the work ran, `update` returns an error, which this code ignores.

## Redraws

iced 0.14 added [reactive rendering](https://docs.rs/crate/iced/latest/source/CHANGELOG.md), which avoids redrawing when nothing has changed. GPUI records which entities a window reads while drawing and redraws that window when one of them is notified. By default it rebuilds the window's whole element tree. Views embedded with `.cached(style)` are skipped until they are notified.

## How each one grows

In iced, a large app accumulates message variants. The usual answer is to give each screen its own state, message, update and view, then map its messages into the parent. That is explicit but repetitive.

In GPUI, a large app accumulates entities that observe each other. `cx.observe` and `cx.subscribe` return a `Subscription` that you must keep, because dropping it ends the subscription. Long observer chains are hard to follow, so keep ownership in one direction. The [architecture guide](/docs/architecture/) shows how GPUI Starter arranges this.

## Which model fits your app?

Choose iced if you want each state change to be a value you can log, replay and test. Choose GPUI if your app is made of many independent stateful views, or needs its layout and text features. Both are pre-1.0.

## Try the GPUI model

Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
