//! Window tests of `Tabs`.

use gpui::{SharedString, TestAppContext, div, prelude::*, px};
use rustcn::{Tabs, TabsContent, TabsList, TabsOrientation, TabsTrigger};

use crate::support::{Log, click, measure, open_window};

fn trigger(value: &'static str) -> TabsTrigger {
    TabsTrigger::new()
        .value(value)
        .child(div().debug_selector(move || value.into()).child(value))
}

fn clicked_values(
    cx: &mut TestAppContext,
    clicked: &'static str,
    disabled: bool,
) -> Vec<SharedString> {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Tabs::new()
            .value("a")
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .child(
                TabsList::new()
                    .child(trigger("a"))
                    .child(trigger("b").disabled(disabled)),
            )
            .into_any_element()
    });
    click(cx, clicked);
    values.borrow().clone()
}

#[gpui::test]
fn only_active_content_is_rendered(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Tabs::new()
            .value("a")
            .child(
                TabsContent::new()
                    .value("a")
                    .child(div().debug_selector(|| "a".into()).child("A")),
            )
            .child(
                TabsContent::new()
                    .value("b")
                    .child(div().debug_selector(|| "b".into()).child("B")),
            )
            .into_any_element()
    });
    assert!(cx.debug_bounds("a").is_some());
    assert!(cx.debug_bounds("b").is_none());
}

#[gpui::test]
fn clicking_trigger_reports_new_value(cx: &mut TestAppContext) {
    assert_eq!(
        clicked_values(cx, "b", false),
        vec![SharedString::from("b")]
    );
}

#[gpui::test]
fn clicking_active_trigger_reports_nothing(cx: &mut TestAppContext) {
    assert!(clicked_values(cx, "a", false).is_empty());
}

#[gpui::test]
fn disabled_trigger_ignores_clicks(cx: &mut TestAppContext) {
    assert!(clicked_values(cx, "b", true).is_empty());
}

#[gpui::test]
fn horizontal_list_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Tabs::new()
            .child(TabsList::new().child(trigger("a")).child(trigger("b")))
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

fn vertical_list(count: usize) -> gpui::AnyElement {
    Tabs::new()
        .orientation(TabsOrientation::Vertical)
        .child(TabsList::new().children(["a", "b", "c"].into_iter().take(count).map(trigger)))
        .into_any_element()
}

#[gpui::test]
fn vertical_list_stacks_triggers(cx: &mut TestAppContext) {
    let one = measure(cx, || vertical_list(1));
    let three = measure(cx, || vertical_list(3));
    assert_eq!(three.height - one.height, (one.height - px(6.)) * 2.);
}

#[gpui::test]
fn content_sits_8px_below_list(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Tabs::new()
            .value("a")
            .child(TabsList::new().child(trigger("a")))
            .child(TabsContent::new().value("a").child(div().h(px(20.))))
            .into_any_element()
    });
    assert_eq!(size.height, px(60.));
}

fn values_after_keys(
    cx: &mut TestAppContext,
    orientation: TabsOrientation,
    keys: &str,
) -> Vec<SharedString> {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Tabs::new()
            .value("a")
            .orientation(orientation)
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .child(
                TabsList::new()
                    .child(trigger("a"))
                    .child(trigger("b"))
                    .child(trigger("c").disabled(true))
                    .child(trigger("d")),
            )
            .into_any_element()
    });
    click(cx, "a");
    cx.simulate_keystrokes(keys);
    values.borrow().clone()
}

#[gpui::test]
fn arrow_home_and_end_keys_activate_enabled_triggers(cx: &mut TestAppContext) {
    let values = values_after_keys(
        cx,
        TabsOrientation::Horizontal,
        "right right right down end home left",
    );
    assert_eq!(values, ["b", "d", "d", "d"].map(SharedString::from));
}

#[gpui::test]
fn vertical_tabs_move_with_up_and_down(cx: &mut TestAppContext) {
    let values = values_after_keys(cx, TabsOrientation::Vertical, "right down");
    assert_eq!(values, vec![SharedString::from("b")]);
}
