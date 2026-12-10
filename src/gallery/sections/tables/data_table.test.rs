// No glob `use gpui_kit::*` here: it would import gpui's `test` proc-macro and
// shadow `#[gpui_kit::test]`. Import only what is needed.
use gpui_kit::component::table::{ColumnSort, TableSelection};
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext, point, px, size};

use super::{DataTableSection, Row, TableGoTo, sort_multi_sort_rows};

/// Columns `StockTableDelegate::new` pins to the left; the table's visible
/// column range counts only the columns that scroll.
const PINNED_LEFT_COLUMNS: usize = 4;

/// `TableState::set_selected_cell` stopped scrolling in kit 0.11, so the
/// Go-to actions scroll on their own; without that they select a cell the
/// user cannot see. Row 10 is inside the stock table's 30rem viewport from
/// the start, so the column scroll is the observable half here.
#[gpui_kit::test]
fn go_to_cell_scrolls_the_table_to_the_selected_cell(cx: &mut TestAppContext) {
    cx.update(gpui_kit::component::theme::init);
    let volume_column = 7 - PINNED_LEFT_COLUMNS;
    // Narrow enough that column 7 starts off-screen.
    let handle = cx.open_window(size(px(480.), px(420.)), |window, cx| {
        DataTableSection::new(window, cx)
    });
    let section = handle.root(cx).unwrap();
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    let selection =
        |cx: &mut VisualTestContext| cx.update(|_, cx| section.read(cx).table.read(cx).selection());
    let visible_cols = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
            section
                .read(cx)
                .table
                .read(cx)
                .visible_range()
                .cols()
                .clone()
        })
    };

    // The action bubbles from the focused element, so click into the table.
    cx.simulate_click(point(px(240.), px(300.)), Modifiers::none());
    assert!(
        matches!(selection(&mut cx), TableSelection::Row(_)),
        "the focusing click must land on a stock table row; selected {:?}",
        selection(&mut cx)
    );
    let before = visible_cols(&mut cx);
    assert!(
        !before.contains(&volume_column),
        "column 7 must start off-screen; visible scrollable cols {before:?}"
    );

    cx.dispatch_action(TableGoTo::Cell107);

    let cols = visible_cols(&mut cx);
    assert_eq!(
        selection(&mut cx),
        TableSelection::Cell(10, 7),
        "Go To Cell 10:7 must select the cell"
    );
    assert!(
        cols.contains(&volume_column),
        "Go To Cell 10:7 must reveal its column; visible scrollable cols {cols:?}"
    );
}

fn multi_sort_row(symbol: &'static str, price: f64, volume: f64) -> Row {
    Row {
        symbol,
        price,
        change_pct: 0.,
        volume,
    }
}

fn symbols(rows: &[Row]) -> Vec<&'static str> {
    rows.iter().map(|row| row.symbol).collect()
}

#[test]
fn multi_sort_orders_by_volume_then_symbol() {
    let mut rows = vec![
        multi_sort_row("MSFT", 428.15, 3_000.),
        multi_sort_row("NVDA", 131.88, 5_000.),
        multi_sort_row("AAPL", 227.48, 3_000.),
        multi_sort_row("AMZN", 205.74, 1_000.),
    ];
    sort_multi_sort_rows(
        &mut rows,
        &[
            ("volume".into(), ColumnSort::Descending),
            ("symbol".into(), ColumnSort::Ascending),
        ],
    );
    assert_eq!(symbols(&rows), ["NVDA", "AAPL", "MSFT", "AMZN"]);
}

#[test]
fn multi_sort_with_no_keys_restores_symbol_order() {
    let mut rows = vec![
        multi_sort_row("TSLA", 248.50, 52_000.),
        multi_sort_row("AAPL", 227.48, 52_000.),
        multi_sort_row("MSFT", 428.15, 31_000.),
    ];
    sort_multi_sort_rows(&mut rows, &[]);
    assert_eq!(symbols(&rows), ["AAPL", "MSFT", "TSLA"]);
}

#[test]
fn multi_sort_drops_default_keys() {
    let mut rows = vec![
        multi_sort_row("ZZZ", 100., 9_000.),
        multi_sort_row("AAA", 100., 1_000.),
        multi_sort_row("MMM", 50., 1.),
    ];
    sort_multi_sort_rows(
        &mut rows,
        &[
            ("price".into(), ColumnSort::Ascending),
            ("volume".into(), ColumnSort::Default),
        ],
    );
    assert_eq!(symbols(&rows), ["MMM", "AAA", "ZZZ"]);
}
