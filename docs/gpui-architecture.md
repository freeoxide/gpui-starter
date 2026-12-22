# GPUI Architecture: Scale-Ready State Design

State design rules for GPUI desktop code. For render loops and idle CPU, see [gpui-performance.md](gpui-performance.md).

---

## 1. GPUI API Facts

These hold for gpui 0.3.0, the version pinned in `Cargo.toml`.

### Global trait bound

```rust
pub trait Global: 'static {}
```

A `Global` does not need `Send` or `Sync`. `set_global` replaces a global and `remove_global` removes it, so globals are not fixed for the app lifetime. Tests can remove them between runs.

### Subscription::detach()

`detach()` consumes the `Subscription` and returns `()`, so the handle cannot be stored afterward:

```rust
// Stored: dropping the Subscription cancels it.
self.subs.push(cx.subscribe(&entity, handler));

// Lives until the emitting or subscribing entity is dropped.
cx.subscribe(&entity, handler).detach();
```

### observe_global bounds

```rust
App::observe_global::<G: Global>(...)                  // requires the Global marker trait
Context<T>::observe_global::<G: 'static>(...)          // requires only 'static
```

### WeakEntity in async tasks

Use `WeakEntity<T>` in async closures that may outlive the entity. A strong `Entity<T>` is fine only in short-lived scoped flows where an ownership cycle cannot form.

---

## 2. State Tiers

Do not put all state in one entity or one global.

| Tier | Mechanism | Examples |
|------|-----------|----------|
| **Hot**: changes often, visible now | `Entity<T>` owned by a window | Active editor draft, in-flight request, selected row |
| **Warm**: medium churn, many items | Normalized value store with typed IDs | Item catalogs, history index rows, environment metadata |
| **Cold**: large or archived, on disk | SQLite plus blob files | Response bodies, stream logs, full history |

---

## 3. Ownership Policy

Do not keep `Vec<Entity<Item>>` as the long-lived store for a catalog or list. Create an entity only for the item being edited.

```rust
// Wrong: every item gets an entity
struct AppState {
    collections: Vec<Entity<Collection>>,
}

// Right: the catalog is a value type keyed by ID; one entity for the active editor
struct AppState {
    catalog: CollectionCatalog,
    active_editor: Option<Entity<CollectionEditor>>,
}
```

---

## 4. Memory Budgets

Set explicit caps for response bodies, stream buffers and history lists. Example values: 2 MiB of preview in memory, 32 MiB per active tab.

When a cap is exceeded, keep the preview in memory, write the full payload to a blob store, and show the UI as truncated with a "load from disk" action.

Use a fixed-size ring buffer for stream buffers, not a `Vec`. Keep `total_received` and `dropped_count` as separate counters.

---

## 5. Streaming and Backpressure

Do not call `cx.notify()` for each incoming message. Drain the channel, then notify once per batch. The code is in [gpui-performance.md](gpui-performance.md#pattern-8-batch-notify-for-high-throughput-streams).

Use bounded channels between the network reader and the UI flush task. On sustained overflow, drop the oldest visible messages, increment the dropped counter, and keep running.

---

## 6. Cancellation Model

Every in-flight operation needs:

1. **Operation ID**, so late responses can be recognized and discarded.
2. **Task handle** stored on the owning entity. Dropping it cancels the task.
3. **Protocol cancellation primitive**, such as an abort handle or token, passed down to the network layer.
4. **Lifecycle state machine** with mutually exclusive states:

```rust
enum OpState {
    Idle,
    Sending,
    Waiting,    // request sent, awaiting response headers
    Receiving,  // streaming response body
    Completed,
    Failed(Error),
    Cancelled,
}
```

Check the operation ID, not entity liveness, to reject stale results:

```rust
while let Some(event) = rx.recv().await {
    if entity.update(cx, |this, cx| {
        if this.active_op_id != operation_id { return; } // stale
        this.process(event, cx);
    }).is_err() {
        break; // entity dropped
    }
}
```

---

## 7. Task Lifecycle

Dropping a `Task<T>` cancels it. Store a handle for long-lived work and call `detach()` for fire-and-forget work:

```rust
struct MyView {
    inflight: Option<Task<()>>,  // assigning a new task cancels the previous one
}

fn start(&mut self, cx: &mut Context<Self>) {
    self.inflight = Some(cx.spawn(async move |this, cx| { /* ... */ }));
    cx.spawn(async move |this, cx| { /* ... */ }).detach();
}
```

---

## 8. Persistence

Use SQLite in WAL mode for structured data. Schema changes go through versioned migrations (see `src/persistence/sqlite/db_migrations.rs`). SQLite is behind the `storage-sqlite` feature. The connection setup in `src/services/storage/runtime.rs` sets:

```sql
PRAGMA journal_mode = WAL;
PRAGMA busy_timeout = 5000;
```

Writes must be crash-safe, and the database needs a compaction or cleanup policy.

Keep large bodies (response payloads, stream transcripts) out of SQLite rows. Store them in a blob store and reference them by ID. The repo has no blob store yet.

---

## 9. Fallible Async

Async work that touches entity state can fail because the entity was dropped. A dropped entity is a normal shutdown path, not an error:

```rust
cx.spawn(async move |this, cx| {
    let result = do_work().await;
    // Err means the entity was released; ignoring it is intentional on shutdown
    this.update(cx, |this, cx| {
        this.on_result(result, cx);
    }).ok();
}).detach();
```

`AsyncApp::update` returns its value directly in gpui 0.3.0. The fallible boundaries are `WeakEntity::update` and window updates, which return a `Result`. Do not `.unwrap()` or `.expect()` entity, window or app updates after an async boundary.

---

## 10. Secrets

Secrets never go into the SQLite database or the blob store. Desktop builds keep sign-in tokens in the OS credential store through the `keyring` crate. See [security.md](security.md) for the storage layout, and `crates/gpui-auth/src/store.rs` and `src/services/auth.rs` for the code.

Export and import flows must redact or rebind secrets explicitly. Logs must never include secret values.

---

## 11. Virtualization

Use virtualization for large list surfaces: history and activity lists, request and folder trees with many nodes, and stream or message viewers. Rendering cost grows with item count, so scrolling and selection slow down at a few hundred items and memory use grows past that. Check each one with a performance test at the largest expected data size.

---

## 12. Entity Reentrancy

Do not call `update` on an entity from inside its own `update`. GPUI panics with "while it is already being updated". The pattern is in [gpui-performance.md](gpui-performance.md#pattern-9-no-re-entrant-updates).

Add regression tests for reentrancy and lifecycle races in entity update flows.

---

## 13. Render Purity

`render()` must not call `cx.notify()`, `cx.subscribe()`, `cx.observe()`, `cx.spawn()`, or update an entity. Any of these can schedule another render. See [gpui-performance.md](gpui-performance.md) for the patterns.
