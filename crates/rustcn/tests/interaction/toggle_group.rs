//! Window tests of `ToggleGroup`.

use gpui::{AnyElement, SharedString, TestAppContext, div, prelude::*, px, size};
use rustcn::{
    IconName, ToggleGroup, ToggleGroupItem, ToggleGroupOrientation, ToggleSize, ToggleVariant,
};

use crate::support::{Log, click, measure, open_window, target};

fn clicked_values(
    cx: &mut TestAppContext,
    group: impl Fn() -> ToggleGroup + 'static,
    item: impl Fn() -> ToggleGroupItem + 'static,
) -> Vec<Vec<SharedString>> {
    let values: Log<Vec<SharedString>> = Log::default();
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
fn clicking_item_reports_new_value(cx: &mut TestAppContext) {
    let values = clicked_values(cx, ToggleGroup::new, ToggleGroupItem::new);
    assert_eq!(values, vec![vec![SharedString::from("a")]]);
}

#[gpui::test]
fn multiple_group_adds_clicked_item_to_value(cx: &mut TestAppContext) {
    let values = clicked_values(
        cx,
        || ToggleGroup::new().multiple(true).value(["b"]),
        ToggleGroupItem::new,
    );
    assert_eq!(
        values,
        vec![vec![SharedString::from("b"), SharedString::from("a")]]
    );
}

#[gpui::test]
fn disabled_group_ignores_clicks(cx: &mut TestAppContext) {
    let values = clicked_values(
        cx,
        || ToggleGroup::new().disabled(true),
        ToggleGroupItem::new,
    );
    assert!(values.is_empty());
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let values = clicked_values(cx, ToggleGroup::new, || {
        ToggleGroupItem::new().disabled(true)
    });
    assert!(values.is_empty());
}

fn icon_group(group: ToggleGroup) -> AnyElement {
    group
        .child(ToggleGroupItem::new().value("bold").icon(IconName::Bold))
        .child(
            ToggleGroupItem::new()
                .value("italic")
                .icon(IconName::Italic),
        )
        .into_any_element()
}

#[gpui::test]
fn items_are_8px_apart_by_default(cx: &mut TestAppContext) {
    let measured = measure(cx, || icon_group(ToggleGroup::new()));
    assert_eq!(measured, size(px(80.), px(32.)));
}

#[gpui::test]
fn spacing_sets_the_gap(cx: &mut TestAppContext) {
    let measured = measure(cx, || icon_group(ToggleGroup::new().spacing(px(4.))));
    assert_eq!(measured, size(px(76.), px(32.)));
}

#[gpui::test]
fn connected_items_use_8px_padding(cx: &mut TestAppContext) {
    let measured = measure(cx, || icon_group(ToggleGroup::new().spacing(px(0.))));
    assert_eq!(measured, size(px(64.), px(32.)));
}

#[gpui::test]
fn connected_outline_items_share_one_border(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        icon_group(
            ToggleGroup::new()
                .spacing(px(0.))
                .variant(ToggleVariant::Outline),
        )
    });
    assert_eq!(measured, size(px(67.), px(32.)));
}

#[gpui::test]
fn vertical_group_stacks_items(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        icon_group(
            ToggleGroup::new()
                .spacing(px(4.))
                .orientation(ToggleGroupOrientation::Vertical),
        )
    });
    assert_eq!(measured, size(px(36.), px(68.)));
}

#[gpui::test]
fn small_group_items_are_28px_high(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        icon_group(ToggleGroup::new().size(ToggleSize::Small))
    });
    assert_eq!(measured, size(px(76.), px(28.)));
}

#[gpui::test]
fn item_style_overrides_the_toggle_size(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        ToggleGroup::new()
            .size(ToggleSize::Large)
            .child(ToggleGroupItem::new().value("a").size_16().child("Aa"))
            .into_any_element()
    });
    assert_eq!(measured, size(px(64.), px(64.)));
}

fn values_after_keys(
    cx: &mut TestAppContext,
    orientation: ToggleGroupOrientation,
    keys: &str,
) -> Vec<Vec<SharedString>> {
    let values: Log<Vec<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let item = |value: &'static str| {
            ToggleGroupItem::new()
                .value(value)
                .child(div().debug_selector(move || value.into()).child(value))
        };
        ToggleGroup::new()
            .orientation(orientation)
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .child(item("a"))
            .child(item("b").disabled(true))
            .child(item("c"))
            .into_any_element()
    });
    click(cx, "a");
    values.borrow_mut().clear();
    cx.simulate_keystrokes(keys);
    values.borrow().clone()
}

#[gpui::test]
fn arrow_keys_move_focus_to_the_next_enabled_item_and_wrap(cx: &mut TestAppContext) {
    let values = values_after_keys(
        cx,
        ToggleGroupOrientation::Horizontal,
        "right space right enter left space",
    );
    let expected = ["c", "a", "c"].map(|value| vec![SharedString::from(value)]);
    assert_eq!(values, expected);
}

#[gpui::test]
fn vertical_group_moves_focus_with_up_and_down(cx: &mut TestAppContext) {
    let values = values_after_keys(cx, ToggleGroupOrientation::Vertical, "right down space");
    assert_eq!(values, vec![vec![SharedString::from("c")]]);
}
