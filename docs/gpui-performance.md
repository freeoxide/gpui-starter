# GPUI Performance: Render Loops and Idle CPU

Patterns that cause render loops or idle CPU in GPUI views, with the fix for each.
State design rules are in [gpui-architecture.md](gpui-architecture.md).

## Core Rule: render() is a pure projection

`render()` reads state and returns elements. A mutation inside it that calls `cx.notify()`
schedules another render, which can run the same mutation again.

```rust
// BAD: entity.update() inside render schedules another render
fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    self.table.update(cx, |state, cx| {
        state.delegate_mut().set_rows(self.compute_rows());
        state.refresh(cx); // notify -> render -> notify -> ...
    });
    div()
}
```

Keep these out of `render()`: `entity.update()`, `cx.notify()`, `cx.subscribe()`, `cx.observe()`,
`cx.spawn()`, and any setter that emits an event, such as an input's `set_value`.
`cx.subscribe()` and `cx.observe()` are the easiest to miss. Called on every frame and
detached, they add subscriptions without bound.

## Pattern 1: Push data from the event handler

Push data from the handler that received it. Render is not involved:

```rust
fn on_data_received(&mut self, data: Data, cx: &mut Context<Self>) {
    self.rows = build_rows(&data);
    self.table.update(cx, |t, cx| {
        t.delegate_mut().set_rows(self.rows.clone());
        t.refresh(cx);
    });
    cx.notify();
}
```

If the data can only be built during render, use a dirty flag. Set it in the handler and clear
it in render before the push:

```rust
struct MyView {
    data_dirty: bool,
    table: Entity<TableState<MyDelegate>>,
}

// In render: the one exception to keeping work out of render
if std::mem::take(&mut self.data_dirty) {
    self.table.update(cx, |t, cx| {
        t.delegate_mut().set_rows(self.rows.clone());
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

Clearing the flag before the update means a re-render caused by the update does not enter the
block again.

## Pattern 2: Guard notify() against no-op changes

Each `cx.notify()` schedules a re-render. Call it only when the state changed:

```rust
fn on_something(&mut self, new_val: String, cx: &mut Context<Self>) {
    if self.value != new_val {
        self.value = new_val;
        cx.notify();
    }
}
```

Apply the same check in `cx.observe()` callbacks that reload external data:

```rust
cx.observe(&session, |this, _, cx| {
    let new_catalog = load_catalog();
    if this.catalog != new_catalog {
        this.catalog = new_catalog;
        cx.notify();
    }
}).detach();
```

## Pattern 3: Bidirectional sync lives in event handlers

When two inputs mirror each other, such as a URL field and a params editor, give each direction
its own subscription. Syncing from render loops: render sets a value, the value emits
`Change`, the change notifies, and render runs again.

```rust
fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    // URL field to params editor
    cx.subscribe_in(&url_input, window, |this, input, event: &InputEvent, window, cx| {
        if let InputEvent::Change = event {
            let url = input.read(cx).value().to_string();
            this.sync_params_from_url(&url, window, cx);
        }
    }).detach();
    // Params editor to URL field, only when the URL differs
    cx.subscribe_in(&params_editor, window, |this, _, event, window, cx| {
        if let ParamsEvent::Changed = event {
            let new_url = this.build_url_from_params();
            if this.model.url != new_url {
                this.url_input.update(cx, |s, cx| s.set_value(new_url.clone(), window, cx));
                this.model.url = new_url;
            }
        }
    }).detach();
    Self { /* ... */ }
}
```

A re-entrancy guard can hide the loop for one pass, but the render-time sync still restarts it.
Remove the sync from render first.

## Pattern 4: Clear subscriptions before rebuilding rows

Each `Subscription` stays registered while it is held. When child rows are rebuilt, clear the
old subscriptions first. Otherwise the list gains one subscription per row on every rebuild.

```rust
struct MyView {
    rows: Vec<Entity<InputState>>,
    row_subs: Vec<Subscription>, // kept apart from long-lived subscriptions
}

fn rebuild_rows(&mut self, data: &[Row], window: &mut Window, cx: &mut Context<Self>) {
    self.row_subs.clear();
    self.rows = data.iter().map(|row| {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(row.value.clone()));
        self.row_subs.push(cx.subscribe_in(&input, window, Self::on_row_changed));
        input
    }).collect();
}
```

## Pattern 5: Observe the narrowest entity

A parent that observes a wide child and runs expensive work, such as database reads or tree
rebuilds, on every notification does that work on every keystroke. Observe the entity that
holds the data:

```rust
// BAD: the parent reloads its catalog on every child notification, including typing
cx.observe(&child, |this, _, cx| {
    this.catalog = load_catalog();
    cx.notify();
}).detach();

// GOOD: reload only when the parent's data changed
fn on_item_saved(&mut self, cx: &mut Context<Self>) {
    self.catalog = load_catalog();
    cx.notify();
}
```

When a broad observer cannot be avoided, compare a revision value before doing the work:

```rust
cx.observe(&child, |this, child, cx| {
    let revision = child.read(cx).revision();
    if this.last_revision == revision { return; }
    this.last_revision = revision;
    this.catalog = load_catalog();
    cx.notify();
}).detach();
```

## Pattern 6: Cache external side effects

Webview loads, file reads and D-Bus calls in render bypass GPUI's change detection and run on
every frame. Compare with the value that was last applied:

```rust
fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
    if self.last_url.as_deref() != Some(&self.url) {
        self.last_url = Some(self.url.clone());
        self.webview.update(cx, |w, _| w.load_url(&self.url));
    }
    div()
}
```

Apply the same check in file watchers. Debounce the callback, then notify observers only if the
loaded content differs from what is applied.

## Pattern 7: Task lifecycle

Dropping a `Task<T>` cancels it. Store the task on the entity, or call `.detach()` for work
that should outlive its handle:

```rust
struct MyView {
    reload_task: Task<()>, // replacing or dropping the entity cancels the previous task
}

fn start_op(&mut self, cx: &mut Context<Self>) {
    self.reload_task = cx.spawn(async move |this, cx| { /* ... */ });
}
```

When a spawned task consumes a channel, stop when the entity is gone, and drop results from
operations that were replaced:

```rust
while let Some(event) = rx.recv().await {
    let alive = entity.update(cx, |this, cx| {
        if this.active_id != operation_id { return; } // stale result
        this.process(event, cx);
    });
    if alive.is_err() { break; }
}
```

## Pattern 8: Batch notify for high-throughput streams

A `cx.notify()` per WebSocket or stream message invalidates the view for every frame that
arrives. Buffer the messages and notify once per flush:

```rust
let (tx, mut rx) = mpsc::channel::<Message>(256);

cx.spawn(async move |this, cx| {
    while let Some(msg) = rx.recv().await {
        this.update(cx, |this, _| this.buffer.push(msg)).ok();
        while let Ok(msg) = rx.try_recv() {
            this.update(cx, |this, _| this.buffer.push(msg)).ok();
        }
        this.update(cx, |_, cx| cx.notify()).ok();
    }
}).detach();
```

Keep the buffer bounded, as a ring buffer rather than a `Vec`, so memory does not grow over a
long session.

## Pattern 9: No re-entrant updates

Calling `update()` on an entity from inside its own update panics.
Set the next state and notify. Render observes the new state:

```rust
// BAD: calls self.update() from inside self's update closure
fn do_work(&mut self, cx: &mut Context<Self>) {
    self.helper(cx); // helper calls cx.update on Self
}

// GOOD
fn do_work(&mut self, cx: &mut Context<Self>) {
    self.state = next_state;
    cx.notify();
}
```

## Checklist

Check these before shipping a view or subscriber:

- [ ] `render()` has no `entity.update()`, `cx.notify()`, `cx.subscribe()`, `cx.observe()`, `cx.spawn()`, or external I/O
- [ ] Every `cx.notify()` sits behind a change check
- [ ] Bidirectional sync runs in event handlers, not in render
- [ ] Row-rebuild code clears its subscription list before creating rows
- [ ] Observers read from the narrowest entity that holds the changed data
- [ ] External side effects are cached and compared before they are applied again
- [ ] High-throughput streams use a bounded buffer and notify once per flush
- [ ] Every `Task<T>` is stored on an entity or detached
- [ ] Async tasks stop when the entity is gone and drop results from replaced operations
- [ ] No re-entrant mutable updates on the same entity
