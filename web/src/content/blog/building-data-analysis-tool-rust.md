---
title: "Build a Data Analysis Desktop App in Rust"
description: "Build a Rust data analysis app with GPUI: load files off the UI thread, show large results in a virtualized DataTable, and downsample points for charts."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, data-analysis, GPUI]
draft: false
---

To build a data analysis app in Rust, keep the dataset in columnar form, run every load and query on a background thread, and render only what is visible. GPUI with gpui-component supplies the last part: a virtualized `DataTable` and a set of chart components.

GPUI Starter includes both components. It does not include a dataframe engine, so choose one, such as [Polars](https://docs.rs/polars) or [DataFusion](https://docs.rs/datafusion), and add it to `Cargo.toml`.

## Load data without blocking the window

GPUI renders on the main thread. Parsing a file there freezes the window until it finishes. Move the work to the background executor and apply the result in one update:

```rust
struct Workspace {
    dataset: Option<Arc<Dataset>>,
    error: Option<String>,
    load_task: Option<Task<()>>,
}

impl Workspace {
    fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.load_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { Dataset::read(&path) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(dataset) => this.dataset = Some(Arc::new(dataset)),
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        }));
    }
}
```

`Dataset` is your type. Storing the task in `load_task` matters: opening a second file drops the first task, so an old result cannot overwrite a new one. A parse that has already started still runs to its end in the background.

Wrap the data in `Arc`. The table, the charts and a running query can then share it without copying.

## Choose a memory layout

Aggregations usually read a few columns across many rows. A `Vec<f64>` per column keeps those values together in memory. A `Vec<Row>` puts unrelated fields between them. Use columns for scans and build row values only for the cells on screen.

If the file does not fit in memory, use an engine that scans lazily or streams, and keep only the query result in the UI state.

## Show rows in a virtualized table

`DataTable` renders only the visible rows and columns. You implement `TableDelegate`, which answers questions about size and draws one cell at a time:

```rust
use gpui_kit::component::table::{Column, DataTable, TableDelegate, TableState};
use gpui_kit::{App, Context, IntoElement, Window};

struct ResultTable {
    columns: Vec<Column>,
    rows: Arc<Dataset>,
}

impl TableDelegate for ResultTable {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, index: usize, _: &App) -> Column {
        self.columns[index].clone()
    }

    fn render_td(
        &mut self,
        row: usize,
        column: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        self.rows.format_cell(row, column)
    }
}
```

Create the state once with `cx.new(|cx| TableState::new(delegate, window, cx))` and render `DataTable::new(&state)`. Do not create the state in `render`, or scroll position and selection reset on each frame.

The delegate also has `perform_sort` for header clicks, and `has_more` and `load_more` for paging. For a large sort, compute an index vector in the background and swap it in.

A full example with sorting and a selectable row count is in `src/gallery/sections/tables/data_table.rs`. Run it with `cargo run --features gallery`.

## Draw charts

gpui-component has line, area, bar, candlestick, pie, radar and Sankey charts. A line chart takes an iterator and two accessors:

```rust
use gpui_kit::component::chart::LineChart;

LineChart::new(points)
    .x(|point| point.label.clone())
    .y(|point| point.value)
```

See `src/features/pages/analytics/mod.rs` for charts on a real page.

A chart that is 1,000 pixels wide cannot show a million distinct points. Reduce the series before you pass it in. Keeping the minimum and maximum of each bucket preserves spikes, which averaging hides:

```rust
fn min_max(values: &[f64], buckets: usize) -> Vec<(f64, f64)> {
    if values.is_empty() || buckets == 0 {
        return Vec::new();
    }
    let size = values.len().div_ceil(buckets);
    values
        .chunks(size)
        .map(|chunk| {
            chunk.iter().fold(
                (f64::INFINITY, f64::NEG_INFINITY),
                |(low, high), value| (low.min(*value), high.max(*value)),
            )
        })
        .collect()
}
```

Compute this when the data or zoom level changes, not on each frame.

## Update live data in batches

For a stream, collect samples in a channel and update the view on a timer, for example every 100 ms. Calling `cx.notify()` per sample does more work than anyone can see. Cap the retained history too, or memory grows for as long as the app is open.

## Where Rust and GPUI fit

This stack suits a tool that ships to users as an installed app, reads local files, or needs a large table to stay responsive. For exploratory work, a Python notebook is quicker to change, and its plotting libraries cover far more chart types. A common split is to explore in a notebook, then build the repeated workflow as an app.

## Related pages

- [Performance](/docs/performance/)
- [Rust desktop performance guide](/blog/rust-desktop-performance-guide/)
- [Getting started](/docs/getting-started/)
