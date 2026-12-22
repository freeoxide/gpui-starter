---
title: "GPUI app architecture: state, tasks and ownership"
label: Architecture
description: "Architecture rules for GPUI apps in Rust: entity ownership, globals, async tasks, cancellation, SQLite persistence and secrets, with gpui-starter examples."
---

This page lists the architecture rules gpui-starter follows and the GPUI API details that cause the most bugs. Each section gives the rule and a short example. For project layout, start with [Getting Started](/docs/getting-started/). The API details were checked against `gpui` 0.3.0, the version pinned in `Cargo.toml`. Snippets without a file path are patterns with made-up type names.

## Source layers

Each directory under `src/` is a layer. From lowest to highest: `foundation`, `runtime`, `platform`, `ui`, `persistence`, `state`, `services`, `features`, `gallery`, `shell`, `app`. A file imports only from its own layer and lower ones. Any layer may import `shell::page` and `shell::route`.

When a lower layer needs a higher one, register a handler at startup in `src/app/init.rs`, as `commands::set_handler` does. `tests/architecture.rs` checks the imports, and `src/CONTEXT.md` describes each layer.

## GPUI API facts

### Global trait bound

```rust
pub trait Global: 'static {}
```

A global does not need `Send` or `Sync`. `set_global` replaces a global and `remove_global` removes it, so a global can go away before the app exits. Use `try_global` when it may be missing: `global` and `remove_global` panic.

### Subscription::detach()

`detach()` consumes the `Subscription` and returns `()`, so the handle cannot be stored afterwards:

```rust
// WRONG: detach() returns (), not Subscription
let s: Subscription = cx.subscribe(&entity, handler).detach();

// CORRECT: store the handle to cancel later; dropping it cancels
self.subs.push(cx.subscribe(&entity, handler));

// CORRECT: detach if the subscription should live as long as the entities
cx.subscribe(&entity, handler).detach();
```

### observe_global bounds differ by call site

| Method | Bound on `G` |
|--------|--------------|
| `App::observe_global::<G>` | `G: Global` |
| `Context<T>::observe_global::<G>` | `G: 'static` |

### WeakEntity in async tasks

Use `WeakEntity<T>` in async closures that may outlive the entity. A strong `Entity<T>` in a long-running task can keep the entity alive after its window closes. See [Fallible async](#fallible-async).

## State tiers

| Tier | Churn | Mechanism | Examples |
|------|-------|-----------|----------|
| Hot | Rapid, visible on screen | `Entity<T>` owned by a window | Active editor draft, in-flight request state, selected list row |
| Warm | Medium, many items | Plain values keyed by typed IDs | Item catalogs, index rows, environment metadata |
| Cold | Large or archived | Disk-backed storage | Logs, exported history, large payloads |

Create an `Entity<T>` only for an item the user is editing. Keep everything else as plain values keyed by ID. This bounds the entity count and the subscriptions that go with it.

## Ownership policy

Do not keep `Vec<Entity<Item>>` as the main store for a catalog or list. Each entity brings its own subscriptions and observers.

gpui-starter follows the same split for pages. `AppRoot::new` builds one view per page at startup and stores them in `HashMap<Page, AnyView>` (`src/shell/root/app_root/state.rs`). The `Page` enum itself is a plain value.

## Memory budgets

Set an explicit cap on every buffer that can grow: response bodies, stream buffers and history lists. The image editor's undo history caps both the entry count and the pixel memory it holds (`src/features/pages/image_editor/history.rs`):

```rust
pub(crate) const HISTORY_ENTRY_LIMIT: usize = 40;
pub(crate) const HISTORY_PIXEL_BUDGET: usize = 256 * 1024 * 1024;
```

When a buffer reaches its cap, drop the oldest entries or keep only a preview in memory, and tell the user the data is truncated.

## Streaming and backpressure

Do not call `cx.notify()` for every message at high throughput. It schedules a render per message.

```rust
// WRONG: one notify per message
while let Ok(msg) = rx.recv_async().await {
    weak.update(cx, |this, cx| {
        this.buffer.push(msg);
        cx.notify();
    }).ok();
}

// CORRECT: take everything queued, then notify once
while let Ok(msg) = rx.recv_async().await {
    let mut batch = vec![msg];
    while let Ok(next) = rx.try_recv() {
        batch.push(next);
    }
    let updated = weak.update(cx, |this, cx| {
        this.buffer.extend(batch);
        cx.notify();
    });
    if updated.is_err() {
        break; // entity dropped
    }
}
```

Use bounded channels between the network reader and the UI task. `src/services/streaming.rs` uses a `flume` channel with a capacity of 1024. When a bounded buffer overflows, drop the oldest visible messages, count the drops, and keep the UI responsive. The [performance guide](/docs/performance/) covers the same pattern from the render side.

## Cancellation model

Every in-flight operation needs:

1. **Operation ID**: lets late responses identify and discard stale results.
2. **Task handle**: stored on the owning entity. Dropping it cancels the task.
3. **Protocol cancellation**: an abort handle or token that reaches the network layer.
4. **Lifecycle states that exclude each other**: for example `Sending`, `Waiting`, `Completed` and `Cancelled`.

Check the operation ID to detect stale results. `weak` is a `WeakEntity`, whose `update` returns a `Result`:

```rust
while let Some(event) = rx.recv().await {
    if weak.update(cx, |this, cx| {
        if this.active_op_id != operation_id { return; } // stale: discard
        this.process(event, cx);
    }).is_err() {
        break; // entity dropped
    }
}
```

A successful `weak.update()` or `weak.upgrade()` proves only that the entity still exists. The entity can outlive the operation that was running in it, so compare the ID.

## Task lifecycle

Every `Task<T>` needs an owner. Dropping a task cancels it.

```rust
struct MyView {
    inflight: Option<Task<()>>, // assigning a new task cancels the previous one
}

fn start(&mut self, cx: &mut Context<Self>) {
    // Owned by the view: stored, so it runs until replaced or the view is dropped
    self.inflight = Some(cx.spawn(async move |this, cx| { /* ... */ }));

    // Fire and forget
    cx.spawn(async move |this, cx| { /* ... */ }).detach();
}
```

`Context<T>::spawn` takes an async closure that receives a `WeakEntity<T>` and `&mut AsyncApp`. A task stored in a local variable is cancelled when the function returns. If no entity owns the task, call `.detach()`. See [Pattern 7 in the performance guide](/docs/performance/#pattern-7-explicit-async-task-lifecycle).

## Persistence

Use SQLite in WAL mode for structured data. The storage backend sets this when it opens the database (`src/services/storage/runtime.rs`):

```rust
conn.execute_batch("PRAGMA journal_mode = WAL;\nPRAGMA busy_timeout = 5000;")?;
```

The SQLite backend is compiled with the `storage-sqlite` feature, which the default build includes. Without it, storage uses the in-memory backend in `src/services/storage/memory.rs`, and its contents are lost at exit. Settings are separate: `AppConfig` in `src/state/config_store.rs` is saved to `state.json` in every native build. Schema changes go through migrations in `src/persistence/sqlite/db_migrations.rs`.

Keep large payloads out of SQLite rows. Write them as files and reference them by ID.

## Fallible async

An async task can finish after its window or entity is gone. That is a normal shutdown path, not an error. `WeakEntity::update` returns a `Result` for this reason. `AsyncApp::update` returns the closure's value directly.

```rust
cx.spawn(async move |this, cx| {
    let result = do_work().await;
    // Err means the entity is gone: ignore it, do not unwrap
    let _ = this.update(cx, |state, cx| state.on_result(result, cx));
})
.detach();
```

Do not call `.unwrap()` or `.expect()` on these updates. `crates/gpui-auth/src/controller.rs` logs the error at debug level instead.

## Secrets

Secrets never go into SQLite or any other file. Store them in the OS keyring through `secure_storage`. The auth token store writes its JSON this way (`src/services/auth.rs`):

```rust
crate::services::secure_storage::set_secret_blocking(KEYRING_SERVICE, provider_id, &json)
```

The keyring backend is chosen by Cargo features: `apple-native` (macOS), `windows-native` (Windows Credential Manager) and `linux-native` (Linux). On Linux, `linux-native` uses kernel keyutils, which the `keyring` crate documents as cleared on reboot. Secrets that must survive a reboot need a different backend, such as `linux-native-sync-persistent`, which also needs a running Secret Service daemon. `secure_storage::initialize` probes the keyring at startup and reports the result as a capability.

Export and import flows must redact secrets or bind them again explicitly. Never log secret values. See the [secure storage docs](/docs/secure-storage/) for the full setup.

## Virtualization

Large lists must use virtualization, which renders only the visible rows. Rendering cost grows with the item count, so scrolling and selection slow down as lists grow. This applies to history and activity lists, large trees, and stream or message viewers. `src/ui/widgets/virtual_list.rs` wraps `v_virtual_list` from gpui-component. Test with a dataset at the largest size you expect.

## Entity reentrancy

Do not update an entity from inside its own update. GPUI panics with `cannot update <type> while it is already being updated`.

```rust
// WRONG: nested update of the same entity panics
entity.update(cx, |this, cx| {
    this.helper(cx); // if helper calls entity.update() on this entity, it panics
});

// CORRECT: change state, then notify
entity.update(cx, |this, cx| {
    this.state = next_state;
    cx.notify();
});
```

Add regression tests for reentrancy and lifecycle races. The [testing guide](/docs/testing/) shows deterministic entity tests with `#[gpui_kit::test]`.

## Render purity

`render()` must not call `entity.update()`, `cx.notify()`, `cx.subscribe()`, `cx.observe()` or `cx.spawn()`. Depending on the call, GPUI repeats the work on each render, starts another render, or drops the frame request. Move that work into event handlers or spawned tasks. See the [performance guide](/docs/performance/#checklist).

## Acceptance checklist

Before you ship a new view or subscriber:

- [ ] No `Vec<Entity<_>>` as the main store for a catalog or list
- [ ] Every buffer that can grow has a cap
- [ ] High-throughput streams notify once per batch, not per message
- [ ] Every operation has an ID, a stored `Task` handle and exclusive states
- [ ] No `.unwrap()` or `.expect()` after an async entity, window or app update
- [ ] Secrets are in the keyring; the database holds no secret values
- [ ] Large lists use virtualization and have a test at the target size
- [ ] No nested mutable updates of the same entity
- [ ] `render()` does not update state, notify, subscribe or spawn
