//! Window tests of `Label`.

use gpui::{TestAppContext, div, prelude::*, px, relative, size};
use rustcn::Label;

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn text_label_is_14px_high(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Label::new().child("Your email address").into_any_element()
    });
    assert_eq!(measured.height, px(14.));
}

#[gpui::test]
fn user_line_height_keeps_the_14px_text(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Label::new()
            .line_height(relative(1.375))
            .child("Disabled")
            .into_any_element()
    });
    assert!(measured.height < px(20.), "{:?}", measured.height);
}

#[gpui::test]
fn label_children_are_8px_apart(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Label::new()
            .child(div().size_4())
            .child(div().size_4())
            .into_any_element()
    });
    assert_eq!(measured, size(px(40.), px(16.)));
}

#[gpui::test]
fn label_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "label",
            Label::new()
                .id("label")
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "label");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn disabled_label_ignores_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "label",
            Label::new()
                .id("label")
                .size_full()
                .disabled(true)
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "label");
    assert!(clicks.borrow().is_empty());
}
