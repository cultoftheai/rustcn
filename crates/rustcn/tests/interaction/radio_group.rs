//! Window tests of `RadioGroup`.

use gpui::{FontWeight, SharedString, TestAppContext, div, prelude::*, px, size};
use rustcn::{Checkbox, RadioGroup, RadioGroupItem};

use crate::support::{Log, click, measure, open_window, target};

fn clicked_values(
    cx: &mut TestAppContext,
    group: impl Fn() -> RadioGroup + 'static,
    item: impl Fn() -> RadioGroupItem + 'static,
) -> Vec<SharedString> {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "group",
            group()
                .size_full()
                .on_change(move |value, _, _| log.borrow_mut().push(value))
                .child(item().value("a").size_full().child("A")),
        )
        .into_any_element()
    });
    click(cx, "group");
    values.borrow().clone()
}

#[gpui::test]
fn clicking_item_reports_its_value(cx: &mut TestAppContext) {
    let values = clicked_values(cx, RadioGroup::new, RadioGroupItem::new);
    assert_eq!(values, vec![SharedString::from("a")]);
}

#[gpui::test]
fn clicking_checked_item_does_not_report(cx: &mut TestAppContext) {
    let values = clicked_values(cx, || RadioGroup::new().value("a"), RadioGroupItem::new);
    assert!(values.is_empty());
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let values = clicked_values(cx, RadioGroup::new, || RadioGroupItem::new().disabled(true));
    assert!(values.is_empty());
}

#[gpui::test]
fn disabled_group_ignores_clicks(cx: &mut TestAppContext) {
    let values = clicked_values(cx, || RadioGroup::new().disabled(true), RadioGroupItem::new);
    assert!(values.is_empty());
}

#[gpui::test]
fn items_are_8px_apart(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        RadioGroup::new()
            .child(RadioGroupItem::new().value("a"))
            .child(RadioGroupItem::new().value("b"))
            .into_any_element()
    });
    assert_eq!(measured.height, px(40.));
}

#[gpui::test]
fn radio_is_16px_high(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        RadioGroup::new()
            .child(RadioGroupItem::new().value("a"))
            .into_any_element()
    });
    assert_eq!(measured.height, px(16.));
}

#[gpui::test]
fn item_children_start_12px_after_the_radio(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        RadioGroup::new()
            .w_auto()
            .child(RadioGroupItem::new().value("a").child(div().size_4()))
            .into_any_element()
    });
    assert_eq!(measured, size(px(44.), px(16.)));
}

#[gpui::test]
fn item_style_overrides_the_gap(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        RadioGroup::new()
            .w_auto()
            .child(
                RadioGroupItem::new()
                    .value("a")
                    .gap_2()
                    .child(div().size_4()),
            )
            .into_any_element()
    });
    assert_eq!(measured, size(px(40.), px(16.)));
}

#[gpui::test]
fn item_font_weight_keeps_the_label_text_size(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        RadioGroup::new()
            .w_auto()
            .child(
                RadioGroupItem::new()
                    .value("a")
                    .font_weight(FontWeight::NORMAL)
                    .child("Option"),
            )
            .into_any_element()
    });
    assert_eq!(measured.height, px(16.));
}

fn item(value: &'static str) -> RadioGroupItem {
    RadioGroupItem::new()
        .value(value)
        .child(div().debug_selector(move || value.into()).child(value))
}

fn values_after_keys(
    cx: &mut TestAppContext,
    value: &'static str,
    clicked: &'static str,
    keys: &str,
) -> Vec<SharedString> {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        RadioGroup::new()
            .value(value)
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .child(item("a"))
            .child(item("b").disabled(true))
            .child(item("c"))
            .into_any_element()
    });
    click(cx, clicked);
    values.borrow_mut().clear();
    cx.simulate_keystrokes(keys);
    values.borrow().clone()
}

#[gpui::test]
fn arrow_keys_check_the_next_enabled_item_and_wrap(cx: &mut TestAppContext) {
    let values = values_after_keys(cx, "a", "a", "down down up left right");
    assert_eq!(values, ["c", "c", "c"].map(SharedString::from));
}

#[gpui::test]
fn space_checks_focused_item(cx: &mut TestAppContext) {
    let values = values_after_keys(cx, "", "c", "space");
    assert_eq!(values, vec![SharedString::from("c")]);
}

#[gpui::test]
fn tab_reaches_only_the_checked_item(cx: &mut TestAppContext) {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .child(target("before", Checkbox::new().size_full()))
            .child(
                RadioGroup::new()
                    .value("c")
                    .on_change(move |value, _, _| log.borrow_mut().push(value))
                    .child(item("a"))
                    .child(item("c"))
                    .child(item("d")),
            )
            .into_any_element()
    });
    click(cx, "before");
    cx.simulate_keystrokes("tab down");
    assert_eq!(*values.borrow(), vec![SharedString::from("d")]);
}
