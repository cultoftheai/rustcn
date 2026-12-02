//! Window tests of `Checkbox`.

use gpui::{TestAppContext, div, prelude::*, px};
use rustcn::Checkbox;

use crate::support::{Log, click, measure, open_window, target};

fn clicked_state(cx: &mut TestAppContext, checked: bool) -> Vec<bool> {
    clicked_state_of(cx, checked, false)
}

fn clicked_state_of(cx: &mut TestAppContext, checked: bool, indeterminate: bool) -> Vec<bool> {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "checkbox",
            Checkbox::new()
                .size_full()
                .checked(checked)
                .indeterminate(indeterminate)
                .on_change(move |checked, _, _| log.borrow_mut().push(checked)),
        )
        .into_any_element()
    });
    click(cx, "checkbox");
    values.borrow().clone()
}

#[gpui::test]
fn clicking_checkbox_reports_the_opposite_checked_state(cx: &mut TestAppContext) {
    assert_eq!(clicked_state(cx, false), vec![true]);
    assert_eq!(clicked_state(cx, true), vec![false]);
}

#[gpui::test]
fn clicking_indeterminate_checkbox_reports_checked(cx: &mut TestAppContext) {
    assert_eq!(clicked_state_of(cx, false, true), vec![true]);
}

#[gpui::test]
fn disabled_checkbox_ignores_clicks(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "checkbox",
            Checkbox::new()
                .size_full()
                .disabled(true)
                .on_change(move |checked, _, _| log.borrow_mut().push(checked)),
        )
        .into_any_element()
    });
    click(cx, "checkbox");
    assert!(values.borrow().is_empty());
}

#[gpui::test]
fn checkbox_is_16px_square(cx: &mut TestAppContext) {
    let size = measure(cx, || Checkbox::new().checked(true).into_any_element());
    assert_eq!((size.width, size.height), (px(16.), px(16.)));
}

#[gpui::test]
fn checkbox_takes_the_user_margin(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        div()
            .flex()
            .child(Checkbox::new().ml(px(8.)))
            .into_any_element()
    });
    assert_eq!(size.width, px(24.));
}
