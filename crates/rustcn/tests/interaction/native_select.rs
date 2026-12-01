//! Window tests of `NativeSelect`.

use gpui::{
    Bounds, Modifiers, Pixels, Point, SharedString, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{NativeSelect, NativeSelectOption, NativeSelectSize};

use crate::support::{Log, measure, open_window};

/// The center of the option row `row` of the list open below the trigger `bounds`.
fn row_center(bounds: Bounds<Pixels>, row: usize) -> Point<Pixels> {
    point(
        bounds.left() + px(20.),
        bounds.bottom() + px(8. + 28. * row as f32 + 14.),
    )
}

fn option(value: &'static str) -> NativeSelectOption {
    NativeSelectOption::new().value(value).child(value)
}

/// A window with a select of the options `a`, `b` and `c` at its top left, whose changes go
/// to the returned log.
fn select_window(
    cx: &mut TestAppContext,
    build: impl Fn(NativeSelect) -> NativeSelect + 'static,
) -> (&mut VisualTestContext, Log<SharedString>, Bounds<Pixels>) {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let select = NativeSelect::new()
            .id("select")
            .value("a")
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .children([option("a"), option("b"), option("c")]);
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

fn logged(values: &Log<SharedString>) -> Vec<SharedString> {
    values.borrow().clone()
}

#[gpui::test]
fn clicking_trigger_opens_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![SharedString::from("a")]);
}

#[gpui::test]
fn clicking_option_reports_its_value_and_closes_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![SharedString::from("b")]);

    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![SharedString::from("b")]);
}

#[gpui::test]
fn escape_closes_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select);
    click_at(cx, bounds.center());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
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
fn disabled_select_does_not_open(cx: &mut TestAppContext) {
    let (cx, values, bounds) = select_window(cx, |select| select.disabled(true));
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn disabled_option_ignores_clicks(cx: &mut TestAppContext) {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let select = NativeSelect::new()
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .child(option("a").disabled(true))
            .child(option("b"));
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(div().debug_selector(|| "select".into()).child(select))
            .into_any_element()
    });
    let bounds = cx.debug_bounds("select").expect("select was not rendered");
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![SharedString::from("b")]);
}

#[gpui::test]
fn default_select_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        NativeSelect::new().child(option("a")).into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn small_select_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        NativeSelect::new()
            .size(NativeSelectSize::Small)
            .child(option("a"))
            .into_any_element()
    });
    assert_eq!(size.height, px(28.));
}

fn labeled(value: &'static str, label: &'static str) -> NativeSelectOption {
    NativeSelectOption::new().value(value).child(label)
}

#[gpui::test]
fn select_is_as_wide_as_its_longest_option(cx: &mut TestAppContext) {
    let both = measure(cx, || {
        NativeSelect::new()
            .value("a")
            .child(labeled("a", "A"))
            .child(labeled("department", "Select department"))
            .into_any_element()
    });
    let long = measure(cx, || {
        NativeSelect::new()
            .child(labeled("department", "Select department"))
            .into_any_element()
    });
    let short = measure(cx, || {
        NativeSelect::new()
            .child(labeled("a", "A"))
            .into_any_element()
    });
    assert_eq!(both.width, long.width);
    assert!(long.width > short.width, "{long:?} {short:?}");
}
