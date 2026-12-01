//! Window tests of `Bubble`.

use gpui::{AnyElement, Pixels, TestAppContext, div, prelude::*, px, size};
use rustcn::{Bubble, BubbleAlign, BubbleContent, BubbleGroup, BubbleReactions, BubbleVariant};

use crate::support::{Log, click, measure, open_window, target};

fn block() -> gpui::Div {
    div().w(px(40.)).h(px(20.))
}

fn long_text() -> String {
    "word ".repeat(40)
}

fn text_bubble(variant: BubbleVariant) -> Bubble {
    Bubble::new()
        .variant(variant)
        .child(BubbleContent::new().child(long_text()))
}

fn in_column(width: Pixels, bubble: Bubble) -> AnyElement {
    div()
        .w(width)
        .flex()
        .flex_col()
        .child(bubble)
        .into_any_element()
}

#[gpui::test]
fn content_has_nova_padding(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Bubble::new()
            .child(BubbleContent::new().child(block()))
            .into_any_element()
    });
    assert_eq!(measured, size(px(66.), px(38.)));
}

#[gpui::test]
fn ghost_content_has_no_padding(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Bubble::new()
            .variant(BubbleVariant::Ghost)
            .child(BubbleContent::new().child(block()))
            .into_any_element()
    });
    assert_eq!(measured, size(px(42.), px(22.)));
}

#[gpui::test]
fn long_bubble_wraps_at_80_percent_of_its_column(cx: &mut TestAppContext) {
    let in_column = measure(cx, || {
        in_column(px(400.), text_bubble(BubbleVariant::Default))
    });
    let fixed = measure(cx, || {
        text_bubble(BubbleVariant::Default)
            .w(px(320.))
            .into_any_element()
    });
    assert_eq!(in_column.height, fixed.height);
    assert!(fixed.height > px(63.5), "{fixed:?}");
}

#[gpui::test]
fn ghost_bubble_spans_the_full_column(cx: &mut TestAppContext) {
    let in_column = measure(cx, || {
        in_column(px(400.), text_bubble(BubbleVariant::Ghost))
    });
    let fixed = measure(cx, || {
        text_bubble(BubbleVariant::Ghost)
            .w(px(400.))
            .into_any_element()
    });
    assert_eq!(in_column.height, fixed.height);
}

#[gpui::test]
fn end_bubble_sits_at_the_end_of_its_column(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        let bubble = |selector: &'static str, align: BubbleAlign| {
            Bubble::new()
                .align(align)
                .child(BubbleContent::new().child(block().debug_selector(move || selector.into())))
        };
        div()
            .w(px(400.))
            .flex()
            .flex_col()
            .child(bubble("start", BubbleAlign::Start))
            .child(bubble("end", BubbleAlign::End))
            .into_any_element()
    });
    let start = cx.debug_bounds("start").expect("start was not rendered");
    let end = cx.debug_bounds("end").expect("end was not rendered");
    assert_eq!(start.left(), px(13.));
    assert_eq!(end.right(), px(387.));
}

#[gpui::test]
fn group_spaces_bubbles_8px_apart(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        BubbleGroup::new()
            .child(Bubble::new().child(BubbleContent::new().child(block())))
            .child(Bubble::new().child(BubbleContent::new().child(block())))
            .into_any_element()
    });
    assert_eq!(measured.height, px(84.));
}

#[gpui::test]
fn reactions_do_not_change_the_bubble_size(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Bubble::new()
            .child(BubbleContent::new().child(block()))
            .child(BubbleReactions::new().child("👍"))
            .into_any_element()
    });
    assert_eq!(measured, size(px(66.), px(38.)));
}

#[gpui::test]
fn clicking_bubble_content_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "content",
            Bubble::new().size_full().child(
                BubbleContent::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(())),
            ),
        )
        .into_any_element()
    });
    click(cx, "content");
    assert_eq!(clicks.borrow().len(), 1);
}
