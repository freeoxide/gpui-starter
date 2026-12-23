---
title: "How to make a Rust desktop app faster: GPUI techniques"
description: "Fix a slow Rust desktop app: move work off the main thread, render only visible rows, cache derived data and views in GPUI, debounce input and page data."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, performance, guide]
draft: false
---

Most slow Rust desktop apps have one of four problems: blocking work on the main thread, rendering rows nobody can see, recomputing data on every render, or reacting to every input event. This post has a fix for each, in the order worth checking, with GPUI 0.3.0 code.

Measure first. [How to profile a Rust desktop app](/blog/rust-desktop-performance-profiling/) shows how to find which one you have. At 60 Hz a frame has 16.7 ms, and at 120 Hz it has 8.3 ms.

## 1. Move blocking work off the main thread

File reads, queries and parsing in an event handler freeze the window until they finish. Run them in the background and apply the result:

```rust
fn load_project(&mut self, path: PathBuf, cx: &mut Context<Self>) {
    self.loading = true;
    cx.notify();

    self.load_task = Some(cx.spawn(async move |this, cx| {
        let project = cx
            .background_spawn(async move {
                let data = std::fs::read(&path)?;
                parse_project(&data)
            })
            .await;

        this.update(cx, |this, cx| {
            this.loading = false;
            match project {
                Ok(project) => this.project = Some(project),
                Err(error) => this.error = Some(error.to_string()),
            }
            cx.notify();
        })
        .ok();
    }));
}
```

Put the parsing in the background too, not only the read. `cx.spawn` alone does not help, because it runs on the main thread. [Async patterns](/blog/rust-desktop-async-patterns/) covers cancellation and Tokio.

## 2. Render only the visible rows

A `div` with 10,000 children lays out and paints all of them. `uniform_list` asks for the visible range only:

```rust
uniform_list(
    "results",
    self.rows.len(),
    cx.processor(|this, range: Range<usize>, _window, _cx| {
        range
            .map(|ix| div().h(px(28.)).child(this.rows[ix].title.clone()))
            .collect::<Vec<_>>()
    }),
)
.h_full()
```

Every row must have the same height, and the list needs a bounded height from its parent. For rows of different heights, use GPUI's `list` or gpui-component's virtual list, which gpui-starter wraps in `src/ui/widgets/virtual_list.rs`.

Make `title` a `SharedString`. Cloning one is cheap, while cloning a `String` copies the text.

## 3. Compute when data changes, not when it renders

`render` runs whenever the window redraws, including for unrelated changes. Filtering or sorting there repeats the work each time. Do it when the input changes:

```rust
fn set_query(&mut self, query: String, cx: &mut Context<Self>) {
    self.visible = self
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.title.contains(&query))
        .map(|(ix, _)| ix)
        .collect();
    self.query = query;
    cx.notify();
}
```

Storing indexes avoids copying the rows. A small `format!` in `render` is rarely worth removing. Work that grows with the size of your data is.

## 4. Cache views that rarely change

When an entity that a window has read calls `cx.notify()`, GPUI redraws that window's whole view tree. Splitting a view into smaller entities does not limit this on its own. `.cached(style)` does, by reusing a child's previous output until it changes:

```rust
div()
    .flex()
    .child(self.sidebar.clone().cached(StyleRefinement::default().w(px(240.)).h_full()))
    .child(self.editor.clone())
```

A cached view is sized from the style you pass, not from its content. It is redrawn when it is notified, when its bounds or inherited text style change, or when the window is refreshed.

Good candidates are sidebars, toolbars and previews next to something that updates often.

## 5. Debounce input that starts work

A search that hits the disk or network should wait for a pause in typing. Replacing a stored task cancels the previous one:

```rust
fn on_query_changed(&mut self, query: String, cx: &mut Context<Self>) {
    self.search_task = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
        let results = cx.background_spawn(async move { search(&query) }).await;
        this.update(cx, |this, cx| {
            this.results = results;
            cx.notify();
        })
        .ok();
    }));
}
```

The delay is a trade between wasted work and response time. An in-memory filter over a few hundred items needs none.

## 6. Load large data in pages

Reading a whole table to show its first screen slows startup and holds memory. Fetch a page, and request the next before the user reaches the end:

```rust
fn needs_next_page(&self, visible_end: usize) -> bool {
    !self.loading
        && self.rows.len() < self.total
        && visible_end + PAGE_SIZE > self.rows.len()
}
```

Call it from the scroll handler or when the visible range changes, not from `render`, because starting a load changes state.

## What not to optimize

**Draw calls from row colours.** GPUI stores colour per quad, so alternating row backgrounds still batch. [How GPUI renders](/blog/gpui-rendering-pipeline-deep-dive/) explains what splits a batch.

**Repeated `cx.notify()` calls.** Several before the next frame still cause one draw.

**Collecting children into a `Vec`.** `.children(...)` stores the elements either way.

## Performance in gpui-starter

[gpui-starter](https://github.com/freeoxide/gpui-starter) shows a frame-time reading in the status bar of debug builds and logs a warning above 4 ms. It times the root view's `render` only, not layout, paint or the GPU. The [performance docs](/docs/performance/) list the patterns the template uses.
