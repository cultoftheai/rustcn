//! Window tests of `Link`, and of the hover underline of the link `Button`.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, Hsla, Modifiers, TestAppContext, TextStyle, VisualTestContext, canvas, prelude::*,
    red,
};
use rustcn::{Button, ButtonVariant, Link};

use crate::support::{Log, click, open_window, target};

/// The text style that text inside a link is laid out with.
type Recorded = Rc<Cell<Option<(bool, Hsla)>>>;

/// A child that records whether the text it would lay out is underlined, and its color.
fn recorder(recorded: &Recorded) -> impl IntoElement {
    let recorded = recorded.clone();
    canvas(
        move |_, window, _| {
            let style: TextStyle = window.text_style();
            recorded.set(Some((style.underline.is_some(), style.color)));
        },
        |_, _, _, _| {},
    )
    .size_full()
}

/// A window with `element` in the "link" target, and what its text is laid out with.
fn open_with_recorder(
    cx: &mut TestAppContext,
    build: impl Fn(&Recorded) -> AnyElement + 'static,
) -> (&mut VisualTestContext, Recorded) {
    let recorded = Recorded::default();
    let inner = recorded.clone();
    let cx = open_window(cx, move |_, _| {
        target("link", build(&inner)).into_any_element()
    });
    (cx, recorded)
}

fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let center = cx
        .debug_bounds(selector)
        .expect("element was not rendered")
        .center();
    cx.simulate_mouse_move(center, None, Modifiers::none());
    cx.run_until_parked();
}

fn underlined(recorded: &Recorded) -> bool {
    recorded.get().expect("the text was not laid out").0
}

#[gpui::test]
fn link_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "link",
            Link::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Sign up"),
        )
        .into_any_element()
    });
    click(cx, "link");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn hovered_link_lays_its_text_out_underlined(cx: &mut TestAppContext) {
    let (cx, recorded) = open_with_recorder(cx, |recorded| {
        Link::new()
            .size_full()
            .child(recorder(recorded))
            .into_any_element()
    });
    assert!(!underlined(&recorded));
    hover(cx, "link");
    assert!(underlined(&recorded));
}

#[gpui::test]
fn underlined_link_is_underlined_without_hover(cx: &mut TestAppContext) {
    let (_, recorded) = open_with_recorder(cx, |recorded| {
        Link::new()
            .size_full()
            .underline()
            .child(recorder(recorded))
            .into_any_element()
    });
    assert!(underlined(&recorded));
}

#[gpui::test]
fn hovered_link_lays_its_text_out_in_the_hover_color(cx: &mut TestAppContext) {
    let (cx, recorded) = open_with_recorder(cx, |recorded| {
        Link::new()
            .size_full()
            .hover_text_color(red())
            .child(recorder(recorded))
            .into_any_element()
    });
    assert_ne!(recorded.get().map(|(_, color)| color), Some(red()));
    hover(cx, "link");
    assert_eq!(recorded.get().map(|(_, color)| color), Some(red()));
}

#[gpui::test]
fn hovered_link_button_lays_its_text_out_underlined(cx: &mut TestAppContext) {
    let (cx, recorded) = open_with_recorder(cx, |recorded| {
        Button::new()
            .size_full()
            .variant(ButtonVariant::Link)
            .child(recorder(recorded))
            .into_any_element()
    });
    assert!(!underlined(&recorded));
    hover(cx, "link");
    assert!(underlined(&recorded));
}
