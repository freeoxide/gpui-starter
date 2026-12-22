---
title: "GPUI performance: render loops, notify and idle CPU"
label: Performance
description: "Nine patterns that prevent render loops, wasted renders and idle CPU use in GPUI apps: guarded notify, event-driven sync, batched streams and task ownership."
---

To keep a GPUI app responsive, make `render()` read state and return elements, and call `cx.notify()` only when state changed. The nine patterns below apply that rule to inputs, lists, streams and async tasks.

The API behavior was checked against `gpui` 0.3.0 and `gpui-kit` 1.0.0, the versions gpui-starter pins. Snippets are patterns with made-up type names, not code from the repository.

The [rendering pipeline deep dive](/blog/gpui-rendering-pipeline-deep-dive/) explains the frame lifecycle. For the broader state model that these patterns build on, see the [architecture guide](/docs/architecture/) and the [entity system explained](/blog/gpui-entity-system-explained/).

## Core rule: render() is a pure projection

`render()` must read state and return elements. Nothing else. A mutation in `render()` fails in one of two ways:

- **It loops.** Events, global writes and spawned tasks started in `render()` run after the draw. If a handler then calls `cx.notify()`, the view renders again, starts the same work, and never goes idle.
- **It is not drawn on time.** GPUI does not schedule a frame when `cx.notify()` runs during a draw for an entity the window already shows. The change can stay invisible until something else triggers a render.

```rust
// BAD: rebuilds the rows on every render, and any event the table emits can loop
fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    self.table.update(cx, |state, cx| {
        state.set_rows(self.compute_rows());
        state.refresh(cx);
    });
    div()
}

// BETTER: dirty flag fires once per data change, not every render
// Narrow exception: use only when the data needs render context.
// Prefer pushing data from the event handler itself (see Pattern 1).
fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    if self.rows_dirty {
        self.rows_dirty = false; // cleared BEFORE update so re-render won't re-enter
        self.table.update(cx, |state, cx| {
            state.set_rows(self.cached_rows.clone());
            state.refresh(cx);
        });
    }
    div()
}
```

Keep these calls out of `render()`:

- `set_value` on an input. It resets the selection, the scroll position and the input's undo history each time
- `cx.notify()`
- `cx.subscribe()` or `cx.observe()`
- `cx.spawn()`
- Any entity `update()` that emits events

Each `cx.subscribe()` or `cx.observe()` call registers a new subscription on every render. If you store or detach it, the callbacks pile up. If you drop it, it is cancelled at once and does nothing.

## Pattern 1: Dirty flags for one-time data push

The cleanest approach is to push data from the event handler that caused the change. No render involvement at all.

```rust
fn on_data_received(&mut self, data: Data, cx: &mut Context<Self>) {
    self.rows = build_rows(&data);
    self.table.update(cx, |t, cx| {
        t.set_rows(self.rows.clone());
        t.refresh(cx);
    });
    cx.notify();
}
```

When that is not feasible (for instance, the data must be computed from render context), use a dirty flag. Set the flag in the event handler. Clear it in render before the push.

```rust
struct MyView {
    data_dirty: bool,
    table: Entity<TableState>,
}

// In render: narrow exception; flag cleared before update so re-renders won't re-enter
if std::mem::take(&mut self.data_dirty) {
    self.table.update(cx, |t, cx| {
        t.set_rows(self.rows.clone());
        t.refresh(cx);
    });
}

// In the event handler
fn on_data_received(&mut self, data: Data, cx: &mut Context<Self>) {
    self.rows = build_rows(&data);
    self.data_dirty = true;
    cx.notify();
}
```

The important detail: `std::mem::take` reads and clears in one step. Clearing before the update means a re-render triggered by the update will not re-enter the block.

## Pattern 2: Guard every notify() against no-op changes

Outside a draw, `cx.notify()` on a visible view schedules a re-render. Call it only when state actually changed.

```rust
// BAD: re-renders even when value is identical
fn on_something(&mut self, new_val: String, cx: &mut Context<Self>) {
    self.value = new_val;
    cx.notify();
}

// GOOD
fn on_something(&mut self, new_val: String, cx: &mut Context<Self>) {
    if self.value != new_val {
        self.value = new_val;
        cx.notify();
    }
}
```

The same rule applies to `cx.observe()` callbacks that reload external data:

```rust
cx.observe(&session, |this, _, cx| {
    let new_catalog = load_catalog();
    if this.catalog != new_catalog {   // equality guard
        this.catalog = new_catalog;
        cx.notify();
    }
})
.detach();
```

This pattern is especially important in views that observe entities from the [architecture guide's](/docs/architecture/) hot state tier. A keystroke in a text input can notify several entities. Without guards, each notification becomes a re-render with all the work that entails.

## Pattern 3: Bidirectional sync must be event-driven

When two UI elements stay in sync (for example, a URL bar and a params editor), each direction must live in its own event handler. Never centralize sync in `render()`.

```rust
// BAD: every render overwrites both inputs
fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    self.sync_inputs_from_model(w, cx); // calls set_value: the cursor and scroll position reset
    div()
}

// GOOD: each direction handled in its own subscription
fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    let url_input = cx.new(|cx| InputState::new(window, cx));
    let params_editor = cx.new(|cx| ParamsEditor::new(window, cx));
    // Direction 1: url_input → params editor
    let url_sub = cx.subscribe_in(&url_input, window, |this, input, event: &InputEvent, w, cx| {
        if let InputEvent::Change = event {
            let url = input.read(cx).value();
            this.sync_params_from_url(&url, w, cx);
        }
    });
    // Direction 2: params editor → url_input (guarded)
    let params_sub = cx.subscribe_in(&params_editor, window, |this, _, event: &ParamsEvent, w, cx| {
        if let ParamsEvent::Changed = event {
            let new_url = this.build_url_from_params();
            if this.model.url != new_url {
                this.url_input.update(cx, |s, cx| s.set_value(new_url.clone(), w, cx));
                this.model.url = new_url;
            }
        }
    });
    Self {
        model: RequestModel::default(),
        url_input,
        params_editor,
        _subscriptions: vec![url_sub, params_sub],
    }
}
```

In `gpui-kit` 1.0.0, `InputState::set_value` emits no `InputEvent::Change`, so the second handler does not trigger the first. Do not assume that of your own widgets. Compare values before you write, as the second handler does.

Fix the root cause first. A re-entry guard only hides the cycle while the sync still runs in render.

## Pattern 4: Subscription cleanup on row rebuild

When you rebuild a list of child entities (for example, KV editor rows), clear the old subscriptions first. A stored `Subscription` stays in memory after its row is gone.

```rust
struct MyView {
    rows: Vec<Entity<InputState>>,
    row_subs: Vec<Subscription>, // separate from long-lived subscriptions
}

fn rebuild_rows(&mut self, data: &[Row], window: &mut Window, cx: &mut Context<Self>) {
    self.row_subs.clear(); // drop old Subscription objects first
    self.rows = data.iter().map(|row| {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(row.value.clone()));
        self.row_subs.push(cx.subscribe_in(&input, window, Self::on_row_changed));
        input
    }).collect();
}
```

Without the `clear()`, each rebuild adds one subscription per row and keeps the old ones. After ten rebuilds of a 20-row editor, 200 subscriptions point at rows that are no longer in the view. For more on this class of problem, see the [memory management patterns](/blog/rust-desktop-memory-management/) post.

## Pattern 5: Observe precisely, not broadly

Observe the entity that owns the data you care about. Expensive work in an observer of a wide entity (such as a parent view) runs on every notification, including every keystroke.

```rust
// BAD: AppRoot observes every RequestTabView, reloads catalog on each keystroke
cx.observe(&request_tab, |this, _, cx| {
    this.catalog = load_workspace_catalog(); // SQLite queries on every keypress
    cx.notify();
})
.detach();

// GOOD: reload catalog only when the workspace tree actually mutated
fn on_request_saved(&mut self, cx: &mut Context<Self>) {
    self.catalog = load_workspace_catalog();
    cx.notify();
}
// Incidental RequestTabView notifications (typing, focus) never touch the catalog
```

If you must observe broadly, gate on a revision or identity field:

```rust
cx.observe(&request_tab, |this, tab, cx| {
    let revision = tab.read(cx).revision();
    if this.last_revision == revision { return; }
    this.last_revision = revision;
    this.catalog = load_workspace_catalog();
    cx.notify();
})
.detach();
```

This ties into the hot/warm/cold state model from the [architecture guide](/docs/architecture/). If the data you are reloading is warm state (catalogs, indexes, metadata), reload it only when its source changes.

## Pattern 6: Cache external side effects in render

External calls inside `render()`, such as WebView loads, file reads and D-Bus calls, run every time the view renders. File reads and D-Bus calls also block the UI thread, so move them to a task. For a call that must stay in the render path, cache the last value you applied.

```rust
// BAD: reloads the WebView even when the HTML is identical
fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
    self.webview.update(cx, |w, _| w.load_html(&self.html)); // every render
    div()
}

// GOOD: cache and compare
fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
    if self.last_html.as_deref() != Some(&self.html) {
        self.last_html = Some(self.html.clone());
        self.webview.update(cx, |w, _| w.load_html(&self.html));
    }
    div()
}
```

The same principle applies to file watchers. Debounce the callback and check whether the loaded content actually differs from the currently applied value before notifying observers.

## Pattern 7: Explicit async task lifecycle

Dropping a `Task<T>` handle cancels the task silently. Either store it on the owning entity (for long-lived operations) or call `.detach()` (for true fire-and-forget). Never let a task fall out of scope by accident.

```rust
struct MyView {
    inflight: Option<Task<()>>, // stored → cancels when reassigned or entity drops
}

fn start_op(&mut self, cx: &mut Context<Self>) {
    self.inflight = Some(cx.spawn(async move |this, cx| { /* ... */ }));
    // detach for true fire-and-forget:
    // cx.spawn(async move |this, cx| { /* ... */ }).detach();
}
```

When consuming a channel in a spawned task, break on entity drop and guard with an `operation_id` to discard stale results from cancelled operations. `weak` is a `WeakEntity`, whose `update` returns an error once the entity is gone:

```rust
while let Some(event) = rx.recv().await {
    let updated = weak.update(cx, |this, cx| {
        if this.active_id != operation_id { return; } // stale operation guard
        this.process(event, cx);
    });
    if updated.is_err() {
        break; // entity dropped: stop consuming the channel
    }
}
```

For a deeper treatment of async patterns in GPUI including backpressure and cancellation strategies, see the [async patterns guide](/blog/rust-desktop-async-patterns/).

## Pattern 8: Batch notify for high-throughput streams

A `cx.notify()` per message in a WebSocket or streaming HTTP response requests a render for every incoming message. At high throughput, that keeps the window rendering all the time. Drain the queue and notify once. The task below runs inside `cx.spawn(async move |weak, cx| { ... })`, and `rx` is a bounded `flume` receiver.

```rust
// BAD: notify on every message
while let Ok(msg) = rx.recv_async().await {
    weak.update(cx, |this, cx| {
        this.messages.push_back(msg);
        cx.notify();
    }).ok();
}

// GOOD: take everything queued, then notify once
while let Ok(msg) = rx.recv_async().await {
    let mut batch = vec![msg];
    while let Ok(next) = rx.try_recv() {
        batch.push(next);
    }
    let updated = weak.update(cx, |this, cx| {
        this.messages.extend(batch);
        while this.messages.len() > MAX_MESSAGES {
            this.messages.pop_front();
        }
        cx.notify();
    });
    if updated.is_err() {
        break; // entity dropped
    }
}
```

`messages` is a `VecDeque` with a cap, so memory does not grow over long sessions. `src/services/streaming.rs` has a token stream with a bounded channel. It notifies once per token, so batch it for fast streams.

## Pattern 9: Avoid entity reentrancy

Do not call `update()` on an entity from inside its own update. GPUI panics with `cannot update <type> while it is already being updated`.

```rust
// BAD: calls entity.update() on self from within self's update closure
fn do_work(&mut self, cx: &mut Context<Self>) {
    self.helper(cx); // panics if helper calls cx.entity().update(...)
}

// GOOD: change state directly, then notify
fn do_work(&mut self, cx: &mut Context<Self>) {
    self.state = next_state;
    cx.notify(); // render will observe the new state; no re-entrant update needed
}
```

If you find yourself needing to call `entity.update()` from inside another `entity.update()` on the same entity, restructure so the state change happens directly and the render picks it up. The [state management guide](/blog/state-management-gpui-entities/) covers entity access patterns in more detail.

## Checklist

Check each item before shipping a new view or subscriber.

- `render()` contains no `entity.update()`, `cx.notify()`, `cx.subscribe()`, `cx.observe()`, `cx.spawn()`, or external I/O
- Every `cx.notify()` runs only after a real change
- Bidirectional sync uses event handlers, not render
- Row-rebuild helpers call `row_subs.clear()` before creating new rows
- Observers read only from the narrowest entity that carries the changed data
- External side effects (webview, file, DB) are cached and compared before re-applying
- High-throughput streams batch into a bounded buffer and call `cx.notify()` once per flush
- Every `Task<T>` is either stored on an entity field or explicitly `.detach()`ed
- Async tasks `break` on entity-drop error and check `operation_id` for staleness
- No re-entrant mutable updates on the same entity within a single update path
