---
title: "Memory management in long-running Rust desktop apps"
description: "Keep a Rust desktop app from growing over days of use: reference cycles, GPUI entity lifetimes, bounded caches, buffer reuse and how to find retained memory."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, memory, deep-dive]
draft: false
---

Safe Rust prevents use-after-free, but it does not prevent memory growth. A desktop app that stays open for days grows for three usual reasons: reference cycles, collections with no limit, and tasks or callbacks that keep state alive. This post covers how to avoid each and how to find one you already have.

The entity examples use GPUI 0.3.0. The rest applies to any Rust GUI app.

## Break reference cycles with Weak

Two `Rc` or `Arc` values that point at each other are never freed. Make the back-reference weak:

```rust
use std::{cell::RefCell, rc::{Rc, Weak}};

struct TreeNode {
    name: String,
    children: Vec<Rc<RefCell<TreeNode>>>,
    parent: Weak<RefCell<TreeNode>>,
}
```

GPUI entities are reference-counted too, so the same rule applies: a parent holds `Entity<Child>`, and the child holds `WeakEntity<Parent>`.

## Know what keeps a GPUI entity alive

An entity is dropped when its last strong handle goes away. Closing a window drops the handles that window's views held, but not handles stored elsewhere. Look for these:

- **A global or cache** that stores `Entity<T>`.
- **A detached task** that captured a strong handle. The entity lives until the task ends, which is never for a loop.
- **A closure stored on the entity itself**, such as a `Task` or `Subscription` field, that captured a strong handle to that same entity. That is a cycle.

Use the weak handle that `cx.spawn` provides, and let the loop end when the entity is gone:

```rust
self.poll_task = Some(cx.spawn(async move |this, cx| {
    loop {
        cx.background_executor().timer(Duration::from_secs(30)).await;
        if this.update(cx, |this, cx| this.refresh(cx)).is_err() {
            break;
        }
    }
}));
```

Store subscriptions on the entity that uses them, so they are dropped with it. [GPUI entities explained](/blog/gpui-entity-system-explained/) covers the handle types.

Views that are hidden are not necessarily dropped. In gpui-starter, `AppRoot` creates one view per page at startup and keeps them all, so a page that loads large data has to release it itself.

## Give every collection a limit

Anything that grows with use needs a maximum: caches, logs, undo history, message lists. For a list of recent items, a `VecDeque` is enough:

```rust
use std::collections::VecDeque;

struct RecentMessages {
    items: VecDeque<String>,
    capacity: usize,
    dropped: u64,
}

impl RecentMessages {
    fn push(&mut self, message: String) {
        if self.items.len() == self.capacity {
            self.items.pop_front();
            self.dropped += 1;
        }
        self.items.push_back(message);
    }
}
```

When entries vary in size, limit bytes instead of count:

```rust
struct ImageHistory {
    entries: VecDeque<Vec<u8>>,
    bytes: usize,
    max_bytes: usize,
}

impl ImageHistory {
    fn push(&mut self, pixels: Vec<u8>) {
        self.bytes += pixels.len();
        self.entries.push_back(pixels);
        while self.bytes > self.max_bytes && self.entries.len() > 1 {
            if let Some(old) = self.entries.pop_front() {
                self.bytes -= old.len();
            }
        }
    }
}
```

gpui-starter's image editor uses both limits for undo: 40 entries and 256 MiB of pixels (`src/features/pages/image_editor/history.rs`).

For a cache with least-recently-used eviction, use a crate such as `lru`. A map that evicts in insertion order is first-in, first-out, and will drop an entry you use constantly.

## Keep large data on disk

A list needs titles, not full documents. Store the bodies in SQLite or files, load one when it is opened, and keep a short preview in memory. The [architecture docs](/docs/architecture/) call this cold state, and the [SQLite tutorial](/blog/sqlite-rust-desktop-tutorial/) covers storage.

## Return a handle from every registration

A global list of callbacks grows forever if nothing removes them. Return a value that unregisters on drop, as GPUI's `Subscription` does:

```rust
type Handlers = Rc<RefCell<HashMap<u64, Box<dyn Fn(&Event)>>>>;

struct Registration {
    id: u64,
    handlers: Weak<RefCell<HashMap<u64, Box<dyn Fn(&Event)>>>>,
}

impl Drop for Registration {
    fn drop(&mut self) {
        if let Some(handlers) = self.handlers.upgrade() {
            handlers.borrow_mut().remove(&self.id);
        }
    }
}

fn register(handlers: &Handlers, id: u64, handler: Box<dyn Fn(&Event)>) -> Registration {
    handlers.borrow_mut().insert(id, handler);
    Registration { id, handlers: Rc::downgrade(handlers) }
}
```

## Reuse buffers only where it shows

If a profile shows one hot loop allocating heavily, keep the buffer between iterations:

```rust
let mut buffer = Vec::with_capacity(64 * 1024);
for path in paths {
    buffer.clear();
    std::fs::File::open(path)?.read_to_end(&mut buffer)?;
    process(&buffer);
}
```

`clear()` keeps the capacity. That is also the drawback: one unusually large file leaves the buffer large. Call `shrink_to(...)` afterwards if that can happen. A pool of buffers is only needed when several tasks work at once.

## Find memory that should have been freed

1. Launch the app, let it settle, and note its memory use.
2. Do something and undo it: open a document and close it.
3. Repeat step 2 twenty times.
4. Compare. Growth on every round is a leak. Growth only on the first is usually a cache or the allocator keeping pages.
5. Use a heap profiler to see which call stack allocated what remains.

[How to profile a Rust desktop app](/blog/rust-desktop-performance-profiling/#profile-memory) covers Instruments, DHAT and LeakSanitizer.

You can also test it. In a GPUI test, drop the owner, run pending tasks, and check the weak handle:

```rust
#[gpui::test]
fn closing_the_editor_frees_it(cx: &mut TestAppContext) {
    let editor = cx.new(Editor::new);
    let weak = editor.downgrade();

    drop(editor);
    cx.run_until_parked();

    assert!(weak.upgrade().is_none());
}
```
