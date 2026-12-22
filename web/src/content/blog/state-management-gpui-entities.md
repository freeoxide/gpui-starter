---
title: "GPUI state management: Entity, Global and Context"
description: "Where to keep state in a GPUI app: entities for active views, globals for app-wide values, plain data for large lists, and SQLite or JSON for persistence."
date: 2026-05-17
updated: 2026-12-22
tags: [GPUI, Rust, architecture]
draft: false
---

GPUI gives you two places to keep state and one way to act on it. `Entity<T>` holds state that views read and change. A `Global` holds one app-wide value per type. `Context<T>` is not storage: it is the handle you use to notify, spawn and subscribe. Large collections belong in neither, but in plain Rust data that an entity or global owns.

This post is about deciding where state goes. For how handles, updates and observers behave, read [GPUI entities explained](/blog/gpui-entity-system-explained/). APIs are from GPUI 0.3.0.

## Which one should I use?

| State | Where it goes |
|---|---|
| Text in an editor, selected row, open panel | Field on the view, or an `Entity<T>` it owns |
| Data shared by several views | One `Entity<T>`, with handles cloned into each view |
| Settings, service handles, feature flags | `Global` |
| Hundreds of records in a list | `Vec` or `HashMap` inside one entity |
| History, logs, large documents | SQLite or files, loaded on demand |

## Entity: state that views own

```rust
struct Editor {
    content: String,
    dirty: bool,
}

let editor = cx.new(|_cx| Editor { content: String::new(), dirty: false });

editor.update(cx, |editor, cx| {
    editor.content.push_str("hello");
    editor.dirty = true;
    cx.notify();
});
```

An entity lives as long as something holds a strong handle to it. It is not tied to a window, so two windows can show the same document by cloning the handle.

## Global: one value per type

```rust
struct ApiSettings {
    endpoint: String,
}

impl Global for ApiSettings {}

cx.set_global(ApiSettings { endpoint: "https://api.example.com".into() });

let endpoint = &cx.global::<ApiSettings>().endpoint;
```

`cx.global::<T>()` panics if the value was never set. Use `cx.try_global::<T>()` where that is possible.

Globals can be observed. `cx.observe_global::<T>(...)` runs after `set_global`, `update_global` or `global_mut`:

```rust
cx.observe_global::<ApiSettings>(|_this, cx| cx.notify()).detach();
```

The callback does not say what changed, and it runs even when the new value equals the old one. For state that changes often or has several kinds of change, an entity with typed events is a better fit.

Globals also hide dependencies. A function that reads five of them needs all five set up in its test. Each `TestAppContext` is a separate app, so globals do not leak between `#[gpui::test]` functions, but every test has to install the ones it uses. Pass values as arguments where you can.

## Keep large lists as plain data

Creating one entity per record is rarely useful:

```rust
struct Library {
    items: Vec<Entity<Item>>, // avoid for large collections
}
```

Each entity is a separate allocation with its own handle and reference count, and reading a field needs a lookup through `cx`. Sorting and filtering go through that lookup for every element. Records that nobody is editing gain nothing in return.

Keep the records as values and create an entity only for the one being edited:

```rust
struct Library {
    items: HashMap<ItemId, Item>,
    order: Vec<ItemId>,
    active_editor: Option<Entity<ItemEditor>>,
}
```

Closing the editor sets `active_editor` to `None`, which drops the entity along with the tasks and subscriptions stored on it. To draw a long list, render only the visible rows with `uniform_list`. The [performance docs](/docs/performance/) show how.

## Hot, warm and cold state

The [architecture docs](/docs/architecture/) sort state by how often it changes and how much of it there is:

- **Hot:** changes often and is on screen, such as input text or a selection. Keep it in an entity owned by the active view.
- **Warm:** many records, moderate change. Keep it in one normalized store keyed by typed IDs.
- **Cold:** large or archived. Keep it on disk, and load previews on demand.

Moving cold data out of memory is what keeps usage bounded in an app that stays open for days. The [SQLite tutorial](/blog/sqlite-rust-desktop-tutorial/) covers the storage side.

## What cx.notify() redraws

GPUI records which entities a window reads while drawing. When one of them calls `cx.notify()`, that window is redrawn on the next frame. There is no virtual DOM and no diff.

The redraw calls `render` for the window's whole view tree, not only for the view that changed. Splitting a view into smaller entities does not change that by itself. To let GPUI reuse a child's previous output, embed it with `.cached(style)`:

```rust
div()
    .flex()
    .child(self.sidebar.clone().cached(StyleRefinement::default().w(px(240.)).h_full()))
    .child(self.editor.clone())
```

A cached view is skipped until it is notified, its bounds, text style, clipping or opacity change, or the window is refreshed.

Keep side effects out of `render`. Do not call `cx.notify()` there, and do not update other entities or spawn tasks that notify again on every pass, because that can redraw forever.

## Batch updates from a stream

When messages arrive faster than frames, drain the queue and update once. This uses a `flume` receiver:

```rust
self.stream_task = Some(cx.spawn(async move |this, cx| {
    while let Ok(first) = rx.recv_async().await {
        let mut batch = vec![first];
        batch.extend(rx.try_iter());

        let updated = this.update(cx, |this, cx| {
            this.messages.extend(batch);
            cx.notify();
        });
        if updated.is_err() {
            break; // the view is gone
        }
    }
}));
```

[Async patterns for Rust desktop apps](/blog/rust-desktop-async-patterns/) covers bounded channels and cancellation.

## Store subscriptions or detach them

`cx.observe` and `cx.subscribe` return a `Subscription` that cancels when dropped. Ignoring the return value means the callback never fires:

```rust
struct Dashboard {
    _subscriptions: Vec<Subscription>,
}

impl Dashboard {
    fn new(source: Entity<DataSource>, cx: &mut Context<Self>) -> Self {
        Self {
            _subscriptions: vec![cx.observe(&source, |_, _, cx| cx.notify())],
        }
    }
}
```

Storing it lets you cancel by clearing the field. `.detach()` keeps it until one of the entities is dropped, with no way to cancel sooner.

A view does not need to observe an entity only to redraw when it changes, provided it reads that entity while rendering: GPUI already tracks the read. Observe when you have to compute something in response.

## Save state across sessions

Keep one owner for persisted state and save after changes settle. In gpui-starter, `AppState` in `src/state/config_store.rs` is a `Global` that wraps the user's settings. Code changes them through one function:

```rust
app_state::update_config(cx, |config| {
    config.show_frame_time = true;
});
```

It writes `state.json` after a 300 ms debounce, using an atomic file write, and flushes pending changes on quit. Window bounds go through the same path. Records and logs go to SQLite instead. [Configuration patterns](/blog/rust-desktop-configuration-patterns/) covers defaults, migrations and safe writes.
