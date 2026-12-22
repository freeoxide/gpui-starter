---
title: "Async patterns for Rust desktop apps with GPUI"
description: "Async Rust in a GPUI desktop app: foreground and background tasks, cancellation by dropping a Task, timeouts, debouncing, batching, Tokio and clean shutdown."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, async, patterns]
draft: false
---

In a GPUI app, run slow work with `cx.background_spawn`, await it inside a `cx.spawn` task on the main thread, and update your entity there. Keep the returned `Task` in a field: dropping it cancels the work. Most of the patterns below are variations on that.

The code uses GPUI 0.3.0. Error types and functions such as `fetch_data` stand in for your own.

## Run slow work in the background

GPUI renders and handles input on the main thread. A synchronous file read, database query or large parse there freezes the window until it returns.

- `cx.spawn(...)` runs a future on the main thread, with access to entities.
- `cx.background_spawn(...)` runs a `Send` future on a thread pool, without access to entities.

```rust
fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
    self.open_task = Some(cx.spawn(async move |this, cx| {
        let result = cx
            .background_spawn(async move { std::fs::read_to_string(&path) })
            .await;

        this.update(cx, |this, cx| {
            match result {
                Ok(text) => {
                    this.text = text;
                    this.error = None;
                }
                Err(error) => this.error = Some(error.to_string()),
            }
            cx.notify();
        })
        .ok();
    }));
}
```

`this` is a `WeakEntity<Self>`. `update` returns `Err` if the entity has been dropped, which is safe to ignore.

Turning the result into state inside the task, as above, keeps the old text on screen when a reload fails and lets the view show the error next to it.

## Cancel work by dropping the Task

A GPUI `Task` is cancelled when it is dropped. That covers three cases without extra code:

- Assigning a new task to the field cancels the previous one.
- Setting the field to `None` cancels on request.
- Dropping the entity cancels everything it stores.

```rust
fn cancel(&mut self, cx: &mut Context<Self>) {
    self.open_task = None;
    cx.notify();
}
```

`.detach()` gives this up: the task runs to completion and cannot be cancelled. Use it for short work that should finish regardless.

Cancellation takes effect at an `.await`. A background closure in the middle of a long synchronous loop keeps running until it yields, so check an `AtomicBool` inside such loops.

## Ignore stale results

Work that cannot be cancelled may finish out of order. Give each request a number and discard results that are not from the latest one:

```rust
self.generation += 1;
let generation = self.generation;

cx.spawn(async move |this, cx| {
    let result = search(query).await;
    this.update(cx, |this, cx| {
        if this.generation != generation {
            return;
        }
        this.results = result;
        cx.notify();
    })
    .ok();
})
.detach();
```

gpui-starter does this for its connectivity probe in `src/services/connectivity.rs`.

## Use Tokio libraries from GPUI

GPUI's executors are not a Tokio runtime. Futures from `reqwest`, `tokio::fs` or `tokio::time` need one, and awaiting them directly in `cx.spawn` fails at run time. Spawn them on a runtime you own, then await the handle:

```rust
let request = runtime.spawn(async move {
    client.get(url).send().await?.error_for_status()?.text().await
});

self.fetch_task = Some(cx.spawn(async move |this, cx| {
    let result = request.await;
    this.update(cx, |this, cx| this.finish_fetch(result, cx)).ok();
}));
```

Dropping `fetch_task` stops the GPUI side only. Tokio [detaches a task when its `JoinHandle` is dropped](https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html), so the request keeps running. Abort it explicitly if that matters:

```rust
struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}
```

Create it with `AbortOnDrop(request.abort_handle())` and store it beside the task. gpui-starter keeps its shared runtime in `src/services/tokio_runtime.rs`.

## Add a timeout

GPUI's `FutureExt` adds `with_timeout`, which uses GPUI's own timer:

```rust
use gpui::FutureExt as _;

let fetch = cx.background_spawn(async move { load_index().await });
let result = fetch
    .with_timeout(Duration::from_secs(5), cx.background_executor())
    .await;

match result {
    Ok(index) => { /* finished in time */ }
    Err(_timeout) => { /* `fetch` was dropped, which cancels it */ }
}
```

Because the timer belongs to GPUI, tests can advance it with a fake clock.

## Batch fast streams

Updating an entity for every message wastes work when messages arrive faster than frames. Wait for one, take whatever else is queued, and update once:

```rust
let (tx, rx) = flume::bounded::<Message>(1024);

self.stream_task = Some(cx.spawn(async move |this, cx| {
    while let Ok(first) = rx.recv_async().await {
        let mut batch = vec![first];
        batch.extend(rx.try_iter());
        let updated = this.update(cx, |this, cx| {
            this.messages.extend(batch);
            cx.notify();
        });
        if updated.is_err() {
            break;
        }
    }
}));
```

The bounded channel is the backpressure. When it is full, `send_async` makes the producer wait. If you would rather lose data than slow the producer, use `try_send` and count what you drop.

GPUI coalesces notifications, so many `cx.notify()` calls before a frame still cause one draw. Batching saves the repeated updates and wakeups, and any observers that run with them.

## Debounce with a replaced Task

To act only after events stop, store a task that starts with a timer. Each event replaces the task and so restarts the wait:

```rust
fn schedule_save(&mut self, cx: &mut Context<Self>) {
    self.save_task = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        this.update(cx, |this, cx| this.save(cx)).ok();
    }));
}
```

This suits search-as-you-type, autosave and validation. Flush pending work on quit, or the last change can be lost.

## Shut down without losing work

Give running tasks a bounded time to finish, then quit:

```rust
fn drain_with_timeout(timeout: Duration, cx: &mut App) -> Task<()> {
    SHUTDOWN_REQUESTED.store(true, Ordering::SeqCst);

    cx.spawn(async move |cx| {
        let started = Instant::now();
        while cx.update(|cx| active_count(cx)) > 0 && started.elapsed() < timeout {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
        }
    })
}
```

Long-running tasks check `SHUTDOWN_REQUESTED` between units of work. Do this before calling `cx.quit()`: futures returned from `on_app_quit` get only 200 ms. gpui-starter waits up to 5 seconds (`src/services/tasks.rs`). [Lifecycle management](/blog/rust-desktop-lifecycle-management/) covers the rest of the sequence.

## Related pages

- [GPUI entities explained](/blog/gpui-entity-system-explained/) for `WeakEntity` and nested updates
- [Testing GPUI applications](/blog/testing-gpui-applications/) for timers and tasks in tests
- [gpui-query](/docs/gpui-query/) for cached server data
