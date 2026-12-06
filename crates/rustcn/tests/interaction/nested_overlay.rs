//! Window tests of a popup that opens inside another popup: a `Select` in a `Popover` or a
//! `Dialog`.

use gpui::{
    AnyElement, Bounds, Modifiers, Pixels, Point, SharedString, TestAppContext, VisualTestContext,
    div, point, prelude::*, px,
};
use rustcn::{Dialog, Popover, PopoverContent, Select, SelectContent, SelectItem, SelectTrigger};

use crate::support::{Log, open_window, rerender};

/// A select of the items `a`, `b` and `c` whose changes go to `values`.
fn select(values: &Log<Option<SharedString>>) -> AnyElement {
    let values = values.clone();
    let items = ["a", "b", "c"].map(|value| SelectItem::new().value(value).child(value));
    div()
        .debug_selector(|| "select".into())
        .child(
            Select::new()
                .id("select")
                .on_change(move |value, _, _| values.borrow_mut().push(value))
                .trigger(SelectTrigger::new())
                .child(SelectContent::new().children(items)),
        )
        .into_any_element()
}

fn in_popover(select: AnyElement) -> AnyElement {
    div()
        .pt(px(100.))
        .pl(px(100.))
        .child(
            Popover::new()
                .open(true)
                .trigger(div().child("Open"))
                .child(PopoverContent::new().child(select)),
        )
        .into_any_element()
}

fn in_dialog(select: AnyElement) -> AnyElement {
    Dialog::new().open(true).child(select).into_any_element()
}

/// The center of the item row `row` of the list open below the trigger `bounds`.
fn row_center(bounds: Bounds<Pixels>, row: usize) -> Point<Pixels> {
    point(
        bounds.left() + px(20.),
        bounds.bottom() + px(4. + 28. * row as f32 + 14.),
    )
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
    cx.run_until_parked();
    rerender(cx);
}

/// Opens the select inside the popup that `wrap` makes and picks its second item.
fn picks_from_a_nested_select(cx: &mut TestAppContext, wrap: fn(AnyElement) -> AnyElement) {
    let values: Log<Option<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| wrap(select(&log)));
    rerender(cx);
    rerender(cx);
    let bounds = cx.debug_bounds("select").expect("select was not rendered");
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 1));
    assert_eq!(*values.borrow(), vec![Some(SharedString::from("b"))]);
}

#[gpui::test]
fn select_in_a_popover_opens_and_picks_an_item(cx: &mut TestAppContext) {
    picks_from_a_nested_select(cx, in_popover);
}

#[gpui::test]
fn select_in_a_dialog_opens_and_picks_an_item(cx: &mut TestAppContext) {
    picks_from_a_nested_select(cx, in_dialog);
}
