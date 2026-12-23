---
title: "From GPUI prototype to production: what to change"
description: "What to fix before shipping a GPUI prototype: state layout, memory limits, stream batching, cancellation, SQLite settings, pure render methods and secrets."
date: 2026-05-31
updated: 2026-12-22
tags: [GPUI, Rust, architecture]
draft: false
---

A GPUI prototype usually keeps everything in one struct, unwraps errors, detaches every task and does work inside `render`. That holds up with ten rows of test data. Before real users arrive, change seven things: where state lives, how much memory it can use, how streams reach the UI, how work is cancelled, how data is stored, what `render` does, and where secrets go.

Each section gives the change and links to a detailed page. APIs are from GPUI 0.3.0.

## 1. Separate state by how it is used

A prototype often has this:

```rust
struct AppState {
    collections: Vec<Entity<Collection>>,
    responses: Vec<Response>,
    settings: Settings,
    active: Option<Entity<Editor>>,
}
```

Everything stays in memory, and every record is an entity. Split it up:

```rust
struct Workspace {
    catalog: HashMap<CollectionId, Collection>, // plain values
    active_editor: Option<Entity<Editor>>,      // one entity, for the open item
}
// Response bodies and history: SQLite or files, loaded on demand
```

[GPUI state management](/blog/state-management-gpui-entities/) explains the choice between entities, globals and values.

## 2. Limit memory

Decide a maximum for every list, buffer and cache, and what happens when it is reached. For large payloads, keep a preview and put the rest on disk:

```rust
const PREVIEW_CAP: usize = 2 * 1024 * 1024;

enum Body {
    Empty,
    InMemory(Vec<u8>),
    OnDisk { path: PathBuf, preview: Vec<u8>, size: u64 },
}
```

Tell the user when they are looking at a preview, and offer the full content. [Memory management](/blog/rust-desktop-memory-management/) covers bounded caches and leaks.

## 3. Batch streams

Updating the UI for each WebSocket or token message wastes work at high rates. Use a bounded channel, drain it, and update once:

```rust
self.stream_task = Some(cx.spawn(async move |this, cx| {
    while let Ok(first) = rx.recv_async().await {
        let mut batch = vec![first];
        batch.extend(rx.try_iter());
        let updated = this.update(cx, |this, cx| {
            this.push_messages(batch);
            cx.notify();
        });
        if updated.is_err() {
            break;
        }
    }
}));
```

When the channel is full, either make the producer wait or drop messages and count them. Choose on purpose. The [architecture docs](/docs/architecture/) cover backpressure.

## 4. Make work cancellable

Store each `Task` on the entity it belongs to instead of calling `.detach()`. Dropping the task cancels it, so closing a view stops its work.

Results can still arrive late, for example from a Tokio task. Tag each request and ignore old ones:

```rust
if this.active_request != request_id {
    return;
}
```

Model the request as an enum, so impossible combinations cannot be represented:

```rust
enum RequestState {
    Idle,
    Running { id: u64, _task: Task<()> },
    Done(Response),
    Failed(String),
}
```

Replacing `Running` with any other state drops its task. [Async patterns](/blog/rust-desktop-async-patterns/) covers aborting Tokio work too.

## 5. Set up storage properly

SQLite with write-ahead logging suits most desktop apps, because readers do not block the writer. Set these on each connection:

```sql
PRAGMA journal_mode = WAL;
PRAGMA busy_timeout = 5000;
PRAGMA foreign_keys = ON;
```

SQLite [leaves foreign keys off by default](https://www.sqlite.org/pragma.html#pragma_foreign_keys), so turn them on if your schema uses them. gpui-starter's schema does not, and it sets only the first two.

`PRAGMA synchronous = NORMAL` makes writes faster in WAL mode. The database stays consistent, but [a power loss can undo the most recent commits](https://www.sqlite.org/pragma.html#pragma_synchronous). Decide whether that is acceptable for your data.

Then:

- Number your migrations from the first release, and run them off the main thread.
- Refuse to open a database written by a newer version.
- Keep large files outside the database, and store their paths.

See the [SQLite tutorial](/blog/sqlite-rust-desktop-tutorial/).

## 6. Keep render free of side effects

`render` should read state and return elements. Do not notify, emit, spawn or update other entities from it. Those calls can schedule another draw, which calls `render` again, and the app then uses CPU while idle.

Move that work to event handlers, to observers, or to the view's constructor. If a render loop is hard to find, log each `render` call and look for one that repeats with no input.

## 7. Store secrets in the OS keychain

Do not put tokens in SQLite, settings files or logs. Use macOS Keychain, Windows Credential Manager or the Linux Secret Service, and keep only a reference in your database:

```sql
INSERT INTO accounts (id, credential_key) VALUES (?1, ?2);
```

Remove secrets from exports and diagnostics as well. See [secure storage](/docs/secure-storage/).

## Before you ship

- Replace `unwrap()` on input, files and network results with errors the user can see.
- Test with far more data than you expect, and leave the app open overnight.
- Install a [panic hook and log files](/blog/rust-desktop-debugging-techniques/).
- Save pending changes on quit. See [lifecycle management](/blog/rust-desktop-lifecycle-management/).
- Try upgrading from an older version's settings and database.

## What gpui-starter covers

[gpui-starter](https://github.com/freeoxide/gpui-starter) provides the parts most apps share: navigation, 24 themes, translations, a command launcher, secure storage, SQLite with migrations, logging and crash reports. The state layout, memory limits and request handling depend on your data, so those remain yours to design.
