---
title: "Error handling and error boundaries in Rust GUI apps"
description: "Handle errors in a Rust GUI app: keep failures in view state, show useful messages, degrade missing features, and know why GPUI cannot catch a render panic."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, errors, patterns]
draft: false
---

In a Rust GUI app, handle expected failures as `Result` values that end up in view state, so the screen can show the problem and a way forward. Do not count on catching panics. In GPUI, a panic during rendering ends the process, so there is no direct equivalent of a React error boundary.

The examples use GPUI and [gpui-starter](https://github.com/freeoxide/gpui-starter). The starter's own pieces are listed in the [error boundaries docs](/docs/error-boundaries/).

## Put the failure in the view state

A view that loads data has at least three states. Give each one a variant, and the compiler makes you draw the error:

```rust
enum LoadState<T> {
    Loading,
    Ready(T),
    Failed(SharedString),
}

struct ProjectList {
    state: LoadState<Vec<String>>,
}

impl ProjectList {
    fn load(&mut self, cx: &mut Context<Self>) {
        self.state = LoadState::Loading;
        cx.notify();
        let task = cx.background_executor().spawn(async { read_projects() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.state = match result {
                    Ok(projects) => LoadState::Ready(projects),
                    Err(err) => LoadState::Failed(err.to_string().into()),
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
```

`read_projects` is your own function. If the user closes the view before the task ends, `this.update` returns an error. That is normal, and `.ok()` ignores it.

## Render the error with an action

```rust
impl Render for ProjectList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.state {
            LoadState::Loading => div().child("Loading projects"),
            LoadState::Ready(projects) => div().children(projects.iter().cloned()),
            LoadState::Failed(message) => div()
                .flex()
                .flex_col()
                .gap_2()
                .child("Could not load your projects.")
                .child(message.clone())
                .child(
                    Button::new("retry")
                        .label("Try again")
                        .on_click(cx.listener(|this, _, _, cx| this.load(cx))),
                ),
        }
    }
}
```

This is the useful part of an error boundary: one section fails, and the rest of the window keeps working. Do it for each section that can fail alone.

## Why you cannot catch a render panic

A panic hook runs when a panic starts. It can write a report, but it does not stop the panic. After the hook, the thread unwinds, and GPUI does not recover from that on its main thread.

So prevent panics in `render`:

- Use `get(i)` instead of indexing.
- Do not `unwrap` data from files, the network or the user.
- Do fallible work before rendering and store the result.

gpui-starter marks the code that renders the active page with `enter_render_path()`, so a [crash report](/blog/rust-desktop-crash-reporting/) can say that the panic came from there. It also has a `RenderErrorPage` with a reload button. That page appears when code sends the `TriggerRenderError` action, as the Error Playground page does. After a real render panic, the process normally ends before another frame could show it.

## Send app-wide errors to one place

Some errors belong to no single view: a failed settings save, a lost database, a failed background job. The starter collects them in `src/services/error_surface.rs`. Each report has a message, a severity, a category and suggested actions:

- **Severity:** `Warning` or `Error`
- **Category:** `Network`, `Storage`, `Rendering`, `Config` or `System`
- **Actions:** `Retry`, `OpenSettings` or `Dismiss`

It keeps the latest 200 in memory, and with the `storage-sqlite` feature it writes them to the database as well. The most recent ones are attached to crash reports.

## Write messages people can act on

Say what failed, what happened to the user's data, and what to do next.

| Unhelpful | Useful |
|---|---|
| An error occurred. | Could not save "notes.md". The disk is full. Free some space and try again. |
| Request failed: 401 | Your session ended. Sign in again. |
| Error code 0x80070005 | Cannot write to this folder. Choose another location. |

Tell the user their work is safe only if your code has confirmed it. Put technical detail in the log, or behind a "Details" button.

## Turn off what does not work

If an optional service is missing, disable that feature and explain why, instead of refusing to start. The starter keeps a status for each one in `src/runtime/capabilities.rs`:

```rust
pub struct CapabilityStatus {
    pub supported: bool,
    pub enabled: bool,
    pub degraded: bool,
    pub reason: Option<SharedString>,
    pub last_error: Option<SharedString>,
}
```

For example, if the SQLite database cannot be opened, storage is marked as degraded with a reason, and the Diagnostics page shows it. `supported` and `degraded` differ for a reason: "not available on this platform" needs a different message from "broken right now".

## Retry only what is safe to repeat

- **Reads:** retry a few times with a growing delay and some randomness.
- **Creates and payments:** a timeout does not mean the request failed. Send an idempotency key, or ask the user.
- **401 or 403:** refresh the session once, then ask the user to sign in.
- **File writes:** write to a temporary file in the same directory, then rename it. The original survives a failed attempt.
- **Validation errors:** do not retry. The result will be the same.

Always stop after a fixed number of attempts and show the failed state.

## Test the failure paths

Failure screens rarely appear during development, so force them. Pass a fake that returns an error and assert that the view reaches `Failed`. In the starter, open the Error Playground page to trigger a failed request, a file error, a background panic and the render error page. [Testing GPUI applications](/blog/testing-gpui-applications/) shows the test setup.
