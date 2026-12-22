---
title: "Build Developer Tools in Rust with GPUI"
description: "Build a log viewer or metrics dashboard in Rust with GPUI: bounded buffers, batched updates, uniform_list virtualization, filtering, and live charts."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, developer-tools, GPUI]
draft: false
---

A desktop log viewer, profiler or metrics dashboard has one main problem: data arrives faster than anyone can read it. In Rust with GPUI, the solution is a bounded buffer, updates applied in batches, and a virtualized list that draws only visible rows. This post builds a log viewer that way, then extends the approach to metrics.

## Collect lines in a bounded buffer

A tool that is left open all day must not grow without limit. A `VecDeque` with a cap drops the oldest line when a new one arrives:

```rust
use std::collections::VecDeque;

const MAX_LINES: usize = 100_000;

struct LogLine {
    level: Level,
    text: SharedString,
}

struct LogViewer {
    lines: VecDeque<LogLine>,
    scroll: UniformListScrollHandle,
    reader: Option<Task<()>>,
}

impl LogViewer {
    fn push(&mut self, batch: Vec<LogLine>) {
        self.lines.extend(batch);
        let excess = self.lines.len().saturating_sub(MAX_LINES);
        self.lines.drain(..excess);
    }
}
```

Show the user when lines have been dropped. A viewer that hides the loss will mislead someone during an incident.

## Apply updates in batches

Read the source on another thread and send lines through a bounded channel. The view takes everything that has queued up, applies it once, then waits a frame or two:

```rust
self.reader = Some(cx.spawn(async move |this, cx| {
    while let Ok(first) = receiver.recv_async().await {
        let batch: Vec<LogLine> = std::iter::once(first)
            .chain(receiver.try_iter())
            .collect();
        let updated = this.update(cx, |this, cx| {
            this.push(batch);
            cx.notify();
        });
        if updated.is_err() {
            break;
        }
        cx.background_executor()
            .timer(Duration::from_millis(33))
            .await;
    }
}));
```

`receiver` is a `flume::Receiver<LogLine>`. The pause limits the view to about 30 updates per second however fast lines arrive. If the source is a network socket or a child process handled by Tokio, spawn the producer on the runtime from `src/services/tokio_runtime.rs`, because GPUI's executor is not a Tokio runtime.

## Render only visible rows

`uniform_list` calls your closure with the visible index range. All rows must have the same height, which suits log lines that do not wrap.

```rust
impl Render for LogViewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        uniform_list(
            "log-lines",
            self.lines.len(),
            cx.processor(|this, range: Range<usize>, _window, _cx| {
                range
                    .filter_map(|index| this.lines.get(index))
                    .map(|line| div().h(px(20.)).child(line.text.clone()))
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full()
    }
}
```

For rows of different heights, such as expandable stack traces, use GPUI's `list` with `ListState`, or the template's wrapper in `src/ui/widgets/virtual_list.rs`.

Follow the tail only while the user is already at the bottom. Scrolling a reader away from the line they are studying is the most common fault in log viewers.

## Filter without rescanning on every frame

Keep a `Vec<usize>` of matching indices and render from that. Rebuild it when the query changes. When lines arrive, test only the new ones. When old lines are dropped, shift or rebuild the indices, or number lines with a counter that never resets.

For a large buffer, run the search on `cx.background_executor()` and store the `Task` in a field. A new query replaces the field, which drops the old task and discards its result.

## Add a metrics dashboard

The same buffer works for metrics. Keep a fixed number of samples per series and sample on a timer. gpui-component provides line, area, bar and other charts under `gpui_kit::component::chart`. The template's `src/features/pages/analytics/mod.rs` uses them on a page.

Reduce each series to roughly one point per horizontal pixel before drawing. Take the maximum in each bucket for latency, since an average hides the spikes you are looking for.

## Keep collection separate from display

- Do not record a tool's own rendering in the metrics it shows.
- Timestamp events at the source, not when the UI receives them.
- Count dropped events in the collector and show the number.
- Let the user pause the display while collection continues.

## Parts the template already has

GPUI Starter supplies the shell around a tool like this: a [command launcher](/docs/command-launcher/) (Cmd+K on macOS, Ctrl+K on Linux and Windows), 24 [themes](/docs/themes/), and a [diagnostics page](/docs/diagnostics/) that shows subsystem state. With `--features gallery`, the component gallery also shows a code editor, data tables and trees.

GPUI also has its own `inspector` and `profiler` Cargo features, which gpui-kit passes through. [Performance](/docs/performance/) covers measuring the app itself.

## Related pages

- [Getting started](/docs/getting-started/)
- [Structured logging with tracing](/blog/integrating-tracing-rust-logging/)
- [Watching files with notify](/blog/integrating-notify-rust-file-watching/), for tailing a log on disk
