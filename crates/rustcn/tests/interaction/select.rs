//! Window tests of `Select`.

use gpui::{
    Bounds, Modifiers, Pixels, Point, SharedString, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{Select, SelectContent, SelectItem, SelectSize, SelectTrigger};

use crate::support::{Log, measure, open_window};

/// The center of the item row `row` of the list open below the trigger `bounds`.
fn row_center(bounds: Bounds<Pixels>, row: usize) -> Point<Pixels> {
    point(
        bounds.left() + px(20.),
        bounds.bottom() + px(4. + 28. * row as f32 + 14.),
    )
}

fn item(value: &'static str) -> SelectItem {
    SelectItem::new().value(value).child(value)
}

/// A window with a select of the items `a`, `b` and `c` at its top left, whose changes go
/// to the returned log.
fn select_window(
    cx: &mut TestAppContext,
    build: impl Fn(Select) -> Select + 'static,
) -> (
    &mut VisualTestContext,
    Log<Option<SharedString>>,
    Bounds<Pixels>,
) {
    let values: Log<Option<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let select = Select::new()
            .id("select")
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .trigger(SelectTrigger::new())
            .child(SelectContent::new().children([item("a"), item("b"), item("c")]));
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .debug_selector(|| "select".into())
                    .child(build(select)),
            )
            .into_any_element()
    });
    let bounds = cx.debug_bounds("select").expect("select was not rendered");
    (cx, values, bounds)
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
}

fn logged(values: &Log<Option<SharedString>>) -> Vec<Option<SharedString>> {
    values.borrow().clone()
}

fn some(value: &'static str) -> Option<SharedString> {
    Some(SharedString::from(value))
}

#[gpui::test]
fn clicking_trigger_opens_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![some("a")]);
}

#[gpui::test]
fn clicking_item_reports_its_value_and_closes_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![some("b")]);

    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![some("b")]);
}

#[gpui::test]
fn unaligned_list_opens_below_the_trigger_with_a_selected_item(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| {
        select.value(some("b")).child(
            SelectContent::new()
                .align_item_with_trigger(false)
                .children([item("a"), item("b"), item("c")]),
        )
    });
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![some("a")]);
}

#[gpui::test]
fn choosing_the_item_without_value_reports_none(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| {
        select.value(some("a")).child(
            SelectContent::new()
                .child(SelectItem::new().child("Pick"))
                .children([item("a"), item("b")]),
        )
    });
    click_at(cx, bounds.center());
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(logged(&values), vec![None]);
}

#[gpui::test]
fn escape_closes_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, bounds.center());
    press(cx, "escape");
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn clicking_outside_closes_the_list_without_a_change(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, bounds.center());
    click_at(cx, point(px(500.), px(500.)));
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn arrow_keys_and_enter_choose_an_item(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, bounds.center());
    press(cx, "down down enter");
    assert_eq!(logged(&values), vec![some("b")]);

    click_at(cx, bounds.center());
    press(cx, "up down space");
    assert_eq!(logged(&values), vec![some("b"), some("a")]);
}

#[gpui::test]
fn disabled_select_does_not_open(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select.disabled(true));
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| {
        select.child(
            SelectContent::new()
                .child(item("a").disabled(true))
                .child(item("b")),
        )
    });
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![some("b")]);
}

#[gpui::test]
fn default_trigger_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Select::new()
            .trigger(SelectTrigger::new().placeholder("Theme"))
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn small_trigger_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Select::new()
            .trigger(SelectTrigger::new().size(SelectSize::Small))
            .into_any_element()
    });
    assert_eq!(size.height, px(28.));
}

#[gpui::test]
fn trigger_takes_the_user_width(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .w(px(400.))
            .child(Select::new().trigger(SelectTrigger::new().w_full().max_w(px(192.))))
            .child(div().debug_selector(|| "after".into()).size(px(1.)))
            .into_any_element()
    });
    let after = cx.debug_bounds("after").expect("marker was not rendered");
    assert_eq!(after.left(), px(192.));
}
