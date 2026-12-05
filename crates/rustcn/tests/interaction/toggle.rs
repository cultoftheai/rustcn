//! Window tests of `Toggle`.

use gpui::{TestAppContext, prelude::*, px, size};
use rustcn::{Icon, IconName, Toggle, ToggleSize};

use crate::support::{Log, click, measure, open_window, target};

fn clicked_state(cx: &mut TestAppContext, pressed: bool) -> Vec<bool> {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "toggle",
            Toggle::new()
                .size_full()
                .pressed(pressed)
                .on_change(move |pressed, _, _| log.borrow_mut().push(pressed))
                .child("Italic"),
        )
        .into_any_element()
    });
    click(cx, "toggle");
    values.borrow().clone()
}

#[gpui::test]
fn clicking_toggle_reports_the_opposite_pressed_state(cx: &mut TestAppContext) {
    assert_eq!(clicked_state(cx, false), vec![true]);
    assert_eq!(clicked_state(cx, true), vec![false]);
}

#[gpui::test]
fn disabled_toggle_ignores_clicks(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "toggle",
            Toggle::new()
                .size_full()
                .disabled(true)
                .on_change(move |pressed, _, _| log.borrow_mut().push(pressed)),
        )
        .into_any_element()
    });
    click(cx, "toggle");
    assert!(values.borrow().is_empty());
}

#[gpui::test]
fn small_toggle_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Toggle::new()
            .size(ToggleSize::Small)
            .child("Go")
            .into_any_element()
    });
    assert_eq!(size.height, px(28.));
}

#[gpui::test]
fn small_toggle_sizes_a_passed_icon_to_14px(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Toggle::new()
            .size(ToggleSize::Small)
            .icon(Icon::new(IconName::Bookmark).filled(true))
            .into_any_element()
    });
    assert_eq!(measured, size(px(34.), px(28.)));
}

#[gpui::test]
fn empty_toggle_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || Toggle::new().into_any_element());
    assert_eq!(measured, size(px(32.), px(32.)));
}

#[gpui::test]
fn space_and_enter_toggle_focused_toggle(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "toggle",
            Toggle::new()
                .size_full()
                .on_change(move |pressed, _, _| log.borrow_mut().push(pressed))
                .child("Italic"),
        )
        .into_any_element()
    });
    click(cx, "toggle");
    cx.simulate_keystrokes("space enter");
    assert_eq!(*values.borrow(), vec![true, true, true]);
}
