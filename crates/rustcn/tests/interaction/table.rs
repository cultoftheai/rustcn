//! Window tests of `Table`.

use gpui::{AnyElement, TestAppContext, div, prelude::*, px};
use rustcn::{Table, TableBody, TableCell, TableHead, TableRow};

use crate::support::{measure, open_window};

fn probe(selector: &'static str) -> AnyElement {
    div()
        .w_full()
        .h(px(10.))
        .debug_selector(move || selector.into())
        .into_any_element()
}

fn inner_widths(cx: &mut TestAppContext, row: fn() -> TableRow) -> (f32, f32) {
    let cx = open_window(cx, move |_, _| {
        div()
            .w(px(400.))
            .child(Table::new().child(TableBody::new().child(row())))
            .into_any_element()
    });
    let mut width = |selector| {
        f32::from(
            cx.debug_bounds(selector)
                .expect("element was not rendered")
                .size
                .width,
        )
    };
    (width("first"), width("second"))
}

#[gpui::test]
fn table_fills_its_parent_width(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .w(px(400.))
            .flex()
            .items_start()
            .child(
                Table::new().child(
                    TableBody::new()
                        .child(TableRow::new().child(TableCell::new().child(probe("cell")))),
                ),
            )
            .into_any_element()
    });
    let bounds = cx.debug_bounds("cell").expect("element was not rendered");
    assert_eq!(bounds.size.width, px(384.));
}

#[gpui::test]
fn table_head_is_40px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || TableHead::new().child("Status").into_any_element());
    assert_eq!(size.height, px(40.));
}

#[gpui::test]
fn table_cell_is_36px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Table::new()
            .child(TableBody::new().child(TableRow::new().child(TableCell::new().child("Paid"))))
            .into_any_element()
    });
    assert_eq!(size.height, px(36.));
}

#[gpui::test]
fn cells_without_width_share_the_row(cx: &mut TestAppContext) {
    let widths = inner_widths(cx, || {
        TableRow::new()
            .child(TableCell::new().child(probe("first")))
            .child(TableCell::new().child(probe("second")))
    });
    assert_eq!(widths, (184., 184.));
}

#[gpui::test]
fn cell_with_width_keeps_it(cx: &mut TestAppContext) {
    let widths = inner_widths(cx, || {
        TableRow::new()
            .child(TableCell::new().w(px(100.)).child(probe("first")))
            .child(TableCell::new().child(probe("second")))
    });
    assert_eq!(widths, (84., 284.));
}

#[gpui::test]
fn col_span_takes_several_shares(cx: &mut TestAppContext) {
    let widths = inner_widths(cx, || {
        TableRow::new()
            .child(TableCell::new().col_span(3).child(probe("first")))
            .child(TableCell::new().child(probe("second")))
    });
    assert_eq!(widths, (276., 92.));
}

#[gpui::test]
fn head_col_span_takes_several_shares(cx: &mut TestAppContext) {
    let widths = inner_widths(cx, || {
        TableRow::new()
            .child(TableHead::new().col_span(3).child(probe("first")))
            .child(TableHead::new().child(probe("second")))
    });
    assert_eq!(widths, (276., 92.));
}
