//! Window tests of `Switch`.

use gpui::{TestAppContext, div, prelude::*, px};
use rustcn::{Switch, SwitchSize};

use crate::support::{Log, click, measure, open_window, target};

fn clicked_state(cx: &mut TestAppContext, checked: bool) -> Vec<bool> {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "switch",
            Switch::new()
                .size_full()
                .checked(checked)
                .on_change(move |checked, _, _| log.borrow_mut().push(checked)),
        )
        .into_any_element()
    });
    click(cx, "switch");
    values.borrow().clone()
}

#[gpui::test]
fn clicking_switch_reports_the_opposite_checked_state(cx: &mut TestAppContext) {
    assert_eq!(clicked_state(cx, false), vec![true]);
    assert_eq!(clicked_state(cx, true), vec![false]);
}

#[gpui::test]
fn disabled_switch_ignores_clicks(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "switch",
            Switch::new()
                .size_full()
                .disabled(true)
                .on_change(move |checked, _, _| log.borrow_mut().push(checked)),
        )
        .into_any_element()
    });
    click(cx, "switch");
    assert!(values.borrow().is_empty());
}

#[gpui::test]
fn default_switch_is_32_by_18_4px(cx: &mut TestAppContext) {
    let size = measure(cx, || Switch::new().into_any_element());
    assert_eq!(size.width, px(32.));
    assert!((size.height - px(18.4)).abs() < px(0.5), "{size:?}");
}

#[gpui::test]
fn small_switch_is_24_by_14px(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Switch::new().size(SwitchSize::Small).into_any_element()
    });
    assert_eq!((size.width, size.height), (px(24.), px(14.)));
}

#[gpui::test]
fn switch_takes_the_user_margin(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        div()
            .flex()
            .child(Switch::new().ml(px(8.)))
            .into_any_element()
    });
    assert_eq!(size.width, px(40.));
}

#[gpui::test]
fn space_and_enter_toggle_focused_switch(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "switch",
            Switch::new()
                .size_full()
                .on_change(move |checked, _, _| log.borrow_mut().push(checked)),
        )
        .into_any_element()
    });
    click(cx, "switch");
    cx.simulate_keystrokes("space enter");
    assert_eq!(*values.borrow(), vec![true, true, true]);
}
