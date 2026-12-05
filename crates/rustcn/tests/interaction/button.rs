//! Window tests of `Button`.

use gpui::{FontWeight, TestAppContext, div, prelude::*, px, rgb, size};
use rustcn::{Button, ButtonSize, Icon, IconName, Spinner};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn button_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            Button::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn disabled_button_ignores_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            Button::new()
                .size_full()
                .disabled(true)
                .on_click(move |_, _, _| log.borrow_mut().push(())),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert!(clicks.borrow().is_empty());
}

#[gpui::test]
fn small_button_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Button::new()
            .size(ButtonSize::Small)
            .child("Go")
            .into_any_element()
    });
    assert_eq!(size.height, px(28.));
}

#[gpui::test]
fn button_with_custom_text_style_keeps_its_text_size(cx: &mut TestAppContext) {
    let plain = measure(cx, || Button::new().child("Pick a date").into_any_element());
    let restyled = measure(cx, || {
        Button::new()
            .font_weight(FontWeight::NORMAL)
            .text_color(rgb(0x737373))
            .child("Pick a date")
            .into_any_element()
    });
    assert_eq!(restyled, plain);
}

#[gpui::test]
fn icon_button_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Button::new()
            .size(ButtonSize::Icon)
            .child(Icon::new(IconName::ArrowUp))
            .into_any_element()
    });
    assert_eq!(measured, size(px(32.), px(32.)));
}

#[gpui::test]
fn small_button_with_only_a_start_spinner_is_34px_wide(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Button::new()
            .size(ButtonSize::Small)
            .spinner_start(Spinner::new())
            .into_any_element()
    });
    assert_eq!(measured, size(px(34.), px(28.)));
}

fn clicks_after_keys(cx: &mut TestAppContext, keys: &str) -> Vec<&'static str> {
    let clicks: Log<&'static str> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let button = |name: &'static str, disabled: bool| {
            let log = log.clone();
            target(
                name,
                Button::new()
                    .id(name)
                    .size_full()
                    .disabled(disabled)
                    .on_click(move |_, _, _| log.borrow_mut().push(name))
                    .child(name),
            )
        };
        div()
            .child(button("a", false))
            .child(button("b", true))
            .child(button("c", false))
            .into_any_element()
    });
    click(cx, "a");
    clicks.borrow_mut().clear();
    cx.simulate_keystrokes(keys);
    clicks.borrow().clone()
}

#[gpui::test]
fn enter_and_space_click_focused_button(cx: &mut TestAppContext) {
    assert_eq!(clicks_after_keys(cx, "enter space"), vec!["a", "a"]);
}

#[gpui::test]
fn tab_reaches_next_enabled_button(cx: &mut TestAppContext) {
    assert_eq!(
        clicks_after_keys(cx, "tab enter shift-tab space"),
        vec!["c", "a"]
    );
}
