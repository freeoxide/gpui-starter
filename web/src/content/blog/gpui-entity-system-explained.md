---
title: "GPUI Entity and WeakEntity explained: update, observe"
description: "How GPUI entities work in Rust: creating, reading and updating an Entity, when to use WeakEntity, observe vs subscribe, and which nested updates panic."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, entities, deep-dive]
draft: false
---

An `Entity<T>` in GPUI is a reference-counted handle to a Rust struct that the `App` owns. You create one with `cx.new()`, read it with `read(cx)`, change it with `update(cx, ...)`, and call `cx.notify()` when observers and views should react. This post covers how each of those operations behaves in GPUI 0.3.0, including the cases that panic.

It is about the mechanics of the type. For choosing between an entity, a global and a plain value, read [GPUI state management](/blog/state-management-gpui-entities/). If you have not built a GPUI app yet, start with [getting started](/docs/getting-started/).

## What is an Entity?

The handle is not the struct. The struct lives in the app's entity map, and `Entity<T>` gives you controlled access to it.

```rust
struct Counter {
    count: usize,
}

let counter: Entity<Counter> = cx.new(|_cx| Counter { count: 0 });
```

Cloning the handle increments a reference count. The `Counter` exists once, and it is dropped after the last strong handle goes away. Entities belong to the app, not to a window, so two windows can hold handles to the same one.

Read with `read()`:

```rust
let count = counter.read(cx).count;
```

Mutate with `update()`:

```rust
counter.update(cx, |counter, cx| {
    counter.count += 1;
    cx.notify();
});
```

`cx.notify()` runs the entity's observers and marks any window that read the entity during its last draw as needing a redraw. Without it the value changes but the screen does not.

A view is also an entity: any `T` that implements `Render` can be used as one through its `Entity<T>`. Older GPUI examples use separate `Model<T>`, `View<T>` and `ViewContext` types. Those do not exist in 0.3.0.

## Entity, WeakEntity and AnyEntity

**`Entity<T>`** is a strong handle. The data stays alive while at least one exists.

**`WeakEntity<T>`** does not keep the data alive. Create one with `entity.downgrade()`, or with `cx.weak_entity()` inside the entity's own methods. Its `update` and `read_with` return a `Result`, because the entity may be gone. `upgrade()` returns an `Option<Entity<T>>`.

**`AnyEntity`** is a type-erased strong handle for collections of mixed types. `any_entity.downcast::<T>()` returns `Result<Entity<T>, AnyEntity>`, so a failed downcast gives the handle back.

## When to use WeakEntity

A strong handle inside a closure or a task keeps the entity alive for as long as that closure or task exists. That has two consequences:

- **A detached task** with a strong handle extends the entity's life until the task ends. If the task loops forever, the entity is never dropped.
- **A task or subscription stored on the entity** whose closure holds a strong handle to that same entity is a true reference cycle. Nothing frees it until you clear the field.

`Context<T>::spawn` avoids both by passing a weak handle as the first argument:

```rust
fn fetch_data(&mut self, cx: &mut Context<Self>) {
    cx.spawn(async move |this, cx| {
        let data = fetch_from_api().await;
        this.update(cx, |this, cx| {
            this.data = Some(data);
            cx.notify();
        })
        .ok();
    })
    .detach();
}
```

`this` is a `WeakEntity<Self>`. If the entity was dropped while the request ran, `update` returns `Err` and the closure does not run. Ignoring that error with `.ok()` is correct here.

Use a weak handle for a child's reference to its parent as well. The parent already owns the child, so a strong handle in the other direction is a cycle.

## Use the inner context inside update

`update` passes a `Context<T>` for the entity being updated. Use that one. The outer `cx` is mutably borrowed for the duration of the call, so touching it is a compile error:

```rust
counter.update(cx, |counter, inner_cx| {
    counter.count += 1;
    inner_cx.notify(); // `cx.notify()` here would not compile
});
```

Naming the inner context `cx` as well shadows the outer one and removes the problem.

## observe vs subscribe

`cx.observe()` runs a callback when another entity calls `cx.notify()`:

```rust
cx.observe(&settings, |this, settings, cx| {
    this.font_size = settings.read(cx).font_size;
    cx.notify();
})
.detach();
```

`cx.subscribe()` runs a callback when another entity emits a typed event. The emitter declares the event type with `EventEmitter`:

```rust
enum DataEvent {
    Reloaded,
}

impl EventEmitter<DataEvent> for DataStore {}

impl DataStore {
    fn finish_reload(&mut self, rows: Vec<Row>, cx: &mut Context<Self>) {
        self.rows = rows;
        cx.emit(DataEvent::Reloaded);
        cx.notify();
    }
}

// In the subscribing entity
cx.subscribe(&data_store, |this, _store, event: &DataEvent, cx| match event {
    DataEvent::Reloaded => {
        this.selected = None;
        cx.notify();
    }
})
.detach();
```

Use `observe` when "it changed" is enough. Use `subscribe` when the handler needs to know what happened.

Both return a `Subscription`. Dropping it cancels the callback, so either store it on your struct or call `.detach()`, which keeps it until one of the two entities is dropped. The callback holds only a weak reference to the subscriber.

Avoid mutual observation. If A notifies whenever B notifies, and B does the same for A, the two can keep triggering each other.

## Which nested updates panic?

GPUI takes an entity's state out of the map while `update` runs. Reading or updating the **same** entity again inside that closure panics with "cannot update ... while it is already being updated":

```rust
counter.update(cx, |_, cx| {
    counter.update(cx, |_, _| {}); // panics
});
```

Nested updates of **different** entities are fine:

```rust
editor.update(cx, |_, cx| {
    toolbar.update(cx, |toolbar, cx| {
        toolbar.enabled = true;
        cx.notify();
    });
});
```

The panic usually appears through an indirect path: A updates B, and B's method updates A. Emitting an event is a good way out, because GPUI delivers events after the current update finishes. `cx.defer(...)` does the same for an arbitrary closure.

## Does every notify cause a render?

No. Notifications are coalesced, so calling `cx.notify()` three times before the next frame still produces one draw. Calling it once at the end of a method is tidier, but it is not a performance fix.

Skipping `notify` when nothing changed does save work:

```rust
fn set_count(&mut self, count: usize, cx: &mut Context<Self>) {
    if self.count != count {
        self.count = count;
        cx.notify();
    }
}
```

A redraw covers the window's whole view tree, except for child views embedded with `.cached(style)` that are not dirty. [GPUI state management](/blog/state-management-gpui-entities/#what-cx-notify-redraws) explains what that means for splitting views.

## spawn vs background_spawn

`cx.spawn()` runs a future on the main thread. It can update entities between `.await` points, and blocking inside it freezes the window.

`cx.background_spawn()` runs a `Send` future on a background thread pool. It has no access to entities. Await its result inside a foreground task:

```rust
fn process_images(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
    self.processing = true;
    cx.notify();

    self.task = Some(cx.spawn(async move |this, cx| {
        let thumbnails = cx
            .background_spawn(async move {
                paths.iter().map(|path| generate_thumbnail(path)).collect::<Vec<_>>()
            })
            .await;

        this.update(cx, |this, cx| {
            this.thumbnails = thumbnails;
            this.processing = false;
            cx.notify();
        })
        .ok();
    }));
}
```

Storing the `Task` in a field ties the work to the entity: dropping the entity, or replacing the field, cancels it. [Async patterns for Rust desktop apps](/blog/rust-desktop-async-patterns/) covers cancellation, timeouts and Tokio.

## Source code to read next

In [gpui-starter](https://github.com/freeoxide/gpui-starter), `src/shell/root/app_root/` is a root view that owns child views and observes a global, and `crates/gpui-auth/src/controller.rs` is an entity that emits typed events (`AuthEvent`).
