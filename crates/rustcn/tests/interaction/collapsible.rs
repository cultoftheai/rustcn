//! Window tests of `Collapsible`.

use gpui::{TestAppContext, div, prelude::*, px};
use rustcn::{Button, ButtonSize, CollapsibleContent, CollapsibleTrigger};

use crate::support::{Log, click, measure, open_window, target};

fn reported_value(cx: &mut TestAppContext, open: bool) -> Vec<bool> {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "trigger",
            CollapsibleTrigger::new()
                .size_full()
                .open(open)
                .on_open_change(move |open, _, _| log.borrow_mut().push(open))
                .child("Toggle"),
        )
        .into_any_element()
    });
    click(cx, "trigger");
    values.borrow().clone()
}

#[gpui::test]
fn clicking_trigger_reports_opposite_value(cx: &mut TestAppContext) {
    assert_eq!(reported_value(cx, false), vec![true]);
    assert_eq!(reported_value(cx, true), vec![false]);
}

#[gpui::test]
fn clicking_button_inside_trigger_reports_open(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .flex()
            .items_start()
            .child(
                div().debug_selector(|| "button".into()).child(
                    CollapsibleTrigger::new()
                        .open(false)
                        .on_open_change(move |open, _, _| log.borrow_mut().push(open))
                        .child(Button::new().size(ButtonSize::Icon)),
                ),
            )
            .into_any_element()
    });
    click(cx, "button");
    assert_eq!(*values.borrow(), vec![true]);
}

#[gpui::test]
fn trigger_is_as_large_as_its_child(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        CollapsibleTrigger::new()
            .child(Button::new().size(ButtonSize::Icon))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(32.), px(32.)));
}

#[gpui::test]
fn open_content_shows_its_children(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        CollapsibleContent::new()
            .open(true)
            .child(div().w(px(40.)).h(px(60.)))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(40.), px(60.)));
}

#[gpui::test]
fn closed_content_takes_no_space(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        div()
            .flex()
            .flex_col()
            .child(div().h(px(20.)))
            .child(CollapsibleContent::new().flex().child(div().h(px(60.))))
            .into_any_element()
    });
    assert_eq!(size.height, px(20.));
}
