//! Window tests of `Combobox`.

use gpui::{
    Bounds, FontWeight, Modifiers, Pixels, Point, SharedString, TestAppContext, VisualTestContext,
    div, point, prelude::*, px,
};
use rustcn::{
    Combobox, ComboboxChips, ComboboxContent, ComboboxGroup, ComboboxInput, ComboboxItem,
    ComboboxLabel, ComboboxTrigger, Icon, IconName, InputGroupAddon, Theme,
};

use crate::support::{Log, measure, open_window};

/// The center of the row `row` of 28px rows that start `top` below the bottom of
/// `bounds`.
fn row_at(bounds: Bounds<Pixels>, top: f32, row: usize) -> Point<Pixels> {
    point(
        bounds.left() + px(20.),
        bounds.bottom() + px(top + 28. * row as f32 + 14.),
    )
}

/// The center of the row `row` of a list open 6px below `bounds`, after its 4px padding.
fn row_center(bounds: Bounds<Pixels>, row: usize) -> Point<Pixels> {
    row_at(bounds, 6. + 4., row)
}

/// The center of the 24px button of the end addon of an input group.
fn end_button(bounds: Bounds<Pixels>) -> Point<Pixels> {
    point(bounds.right() - px(16.), bounds.center().y)
}

fn item(value: &'static str) -> ComboboxItem {
    ComboboxItem::new().value(value).child(value)
}

fn abc() -> ComboboxContent {
    ComboboxContent::new()
        .empty("No items found.")
        .children([item("a"), item("b"), item("c")])
}

/// A window with a combobox of the items `a`, `b` and `c` at its top left, whose changes
/// go to the returned log.
fn combobox_window(
    cx: &mut TestAppContext,
    build: impl Fn(Combobox) -> Combobox + 'static,
) -> (
    &mut VisualTestContext,
    Log<Vec<SharedString>>,
    Bounds<Pixels>,
) {
    let values: Log<Vec<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let combobox = Combobox::new()
            .id("combobox")
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .input(ComboboxInput::new().placeholder("Select"))
            .child(abc());
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .debug_selector(|| "combobox".into())
                    .child(build(combobox)),
            )
            .into_any_element()
    });
    let bounds = cx
        .debug_bounds("combobox")
        .expect("combobox was not rendered");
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

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    cx.run_until_parked();
}

fn logged(values: &Log<Vec<SharedString>>) -> Vec<Vec<SharedString>> {
    values.borrow().clone()
}

fn value(values: &[&'static str]) -> Vec<SharedString> {
    values
        .iter()
        .map(|value| SharedString::from(*value))
        .collect()
}

#[gpui::test]
fn clicking_the_input_opens_the_list_and_an_item_reports_its_value(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![value(&["b"])]);

    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![value(&["b"])]);
}

#[gpui::test]
fn input_is_32px_high_and_214px_wide(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Combobox::new()
            .input(ComboboxInput::new().placeholder("Select a framework"))
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
    assert_eq!(size.width, px(214.));
}

#[gpui::test]
fn typing_filters_the_items(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, bounds.center());
    type_text(cx, "B");
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![value(&["b"])]);
}

#[gpui::test]
fn clicking_the_input_focuses_the_combobox_text(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, bounds.center());
    press(cx, "escape");
    type_text(cx, "b");
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![value(&["b"])]);
}

#[gpui::test]
fn arrow_keys_and_enter_choose_an_item(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, bounds.center());
    press(cx, "escape");
    press(cx, "down");
    press(cx, "down down enter");
    assert_eq!(logged(&values), vec![value(&["b"])]);

    press(cx, "down up enter");
    assert_eq!(logged(&values), vec![value(&["b"]), value(&["c"])]);
}

#[gpui::test]
fn escape_closes_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, bounds.center());
    press(cx, "escape");
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn clicking_outside_closes_the_list_without_a_change(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, bounds.center());
    click_at(cx, point(px(500.), px(500.)));
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn chevron_toggles_the_list(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox);
    click_at(cx, end_button(bounds));
    click_at(cx, end_button(bounds));
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, end_button(bounds));
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![value(&["a"])]);
}

#[gpui::test]
fn clear_button_reports_an_empty_value(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox
            .value(["a"])
            .input(ComboboxInput::new().show_clear(true))
    });
    click_at(cx, end_button(bounds));
    assert_eq!(logged(&values), vec![value(&[])]);

    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![value(&[])]);
}

#[gpui::test]
fn clicking_an_item_in_a_group_reports_its_value(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox.child(
            ComboboxContent::new()
                .child(
                    ComboboxGroup::new()
                        .child(ComboboxLabel::new().child("First"))
                        .child(item("a")),
                )
                .child(
                    ComboboxGroup::new()
                        .child(ComboboxLabel::new().child("Second"))
                        .child(item("b")),
                ),
        )
    });
    click_at(cx, bounds.center());
    click_at(cx, row_at(bounds, 6. + 4. + 28., 0));
    assert_eq!(logged(&values), vec![value(&["a"])]);
}

#[gpui::test]
fn arrow_keys_reach_rows_of_any_height(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox.child(ComboboxContent::new().children((0..12).map(|ix| {
            ComboboxItem::new()
                .value(format!("item-{ix}"))
                .child(format!("Item {ix}"))
                .content(div().h(px(38.)))
        })))
    });
    click_at(cx, bounds.center());
    for _ in 0..12 {
        press(cx, "down");
    }
    press(cx, "enter");
    assert_eq!(logged(&values), vec![value(&["item-11"])]);
}

#[gpui::test]
fn disabled_input_does_not_open(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox.input(ComboboxInput::new().disabled(true))
    });
    click_at(cx, bounds.center());
    click_at(cx, end_button(bounds));
    press(cx, "down");
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox.child(
            ComboboxContent::new()
                .child(item("a").disabled(true))
                .child(item("b")),
        )
    });
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());

    click_at(cx, row_center(bounds, 1));
    assert_eq!(logged(&values), vec![value(&["b"])]);
}

#[gpui::test]
fn enter_chooses_the_first_match_with_auto_highlight(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| combobox.auto_highlight(true));
    click_at(cx, bounds.center());
    type_text(cx, "c");
    press(cx, "enter");
    assert_eq!(logged(&values), vec![value(&["c"])]);
}

#[gpui::test]
fn multiple_choices_toggle_values_and_keep_the_list_open(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox
            .multiple(true)
            .value(["a"])
            .chips(ComboboxChips::new().w(px(240.)))
    });
    click_at(cx, point(bounds.right() - px(20.), bounds.center().y));
    click_at(cx, row_center(bounds, 1));
    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![value(&["a", "b"]), value(&[])]);
}

#[gpui::test]
fn chips_are_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Combobox::new()
            .multiple(true)
            .value(["Next.js"])
            .chips(ComboboxChips::new().w(px(320.)))
            .child(ComboboxContent::new().child(item("Next.js")))
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

/// The center of the remove button of the only chip, whose text is `text_width` wide.
fn chip_remove(bounds: Bounds<Pixels>, text_width: Pixels) -> Point<Pixels> {
    point(
        bounds.left() + px(1. + 4. + 6. + 4. - 4. + 12.) + text_width,
        bounds.center().y,
    )
}

fn chip_text_width(cx: &mut TestAppContext) -> Pixels {
    let theme = Theme::light();
    measure(cx, move || {
        div()
            .text_size(theme.text_xs)
            .font_weight(FontWeight::MEDIUM)
            .child("a")
            .into_any_element()
    })
    .width
}

#[gpui::test]
fn chip_remove_button_reports_the_value_without_it(cx: &mut TestAppContext) {
    let text = chip_text_width(cx);
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox
            .multiple(true)
            .value(["a"])
            .chips(ComboboxChips::new().w(px(240.)))
    });
    click_at(cx, chip_remove(bounds, text));
    assert_eq!(logged(&values), vec![value(&[])]);

    click_at(cx, row_center(bounds, 0));
    assert_eq!(logged(&values), vec![value(&[])]);
}

#[gpui::test]
fn backspace_in_the_empty_input_removes_the_last_chip(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox
            .multiple(true)
            .value(["a", "b"])
            .chips(ComboboxChips::new().w(px(240.)))
    });
    click_at(cx, point(bounds.right() - px(20.), bounds.center().y));
    type_text(cx, "x");
    press(cx, "backspace");
    assert!(logged(&values).is_empty());
    press(cx, "backspace");
    assert_eq!(logged(&values), vec![value(&["a"])]);
}

#[gpui::test]
fn disabled_chips_ignore_remove_clicks(cx: &mut TestAppContext) {
    let text = chip_text_width(cx);
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox
            .multiple(true)
            .value(["a"])
            .chips(ComboboxChips::new().w(px(240.)).disabled(true))
    });
    click_at(cx, chip_remove(bounds, text));
    click_at(cx, bounds.center());
    click_at(cx, row_center(bounds, 0));
    assert!(logged(&values).is_empty());
}

#[gpui::test]
fn addon_keeps_the_input_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Combobox::new()
            .input(
                ComboboxInput::new()
                    .placeholder("Select a timezone")
                    .child(InputGroupAddon::new().child(Icon::new(IconName::Globe))),
            )
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn trigger_opens_the_list_with_a_focused_search_field(cx: &mut TestAppContext) {
    let (cx, values, bounds) = combobox_window(cx, |combobox| {
        combobox.trigger(ComboboxTrigger::new().w(px(256.))).child(
            abc().input(
                ComboboxInput::new()
                    .show_trigger(false)
                    .placeholder("Search"),
            ),
        )
    });
    click_at(cx, bounds.center());
    type_text(cx, "b");
    click_at(cx, row_at(bounds, 6. + 4. + 32. + 4., 0));
    assert_eq!(logged(&values), vec![value(&["b"])]);
}

#[gpui::test]
fn trigger_takes_the_user_width(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Combobox::new()
            .trigger(ComboboxTrigger::new().w(px(256.)))
            .into_any_element()
    });
    assert_eq!(size.width, px(256.));
    assert_eq!(size.height, px(32.));
}
