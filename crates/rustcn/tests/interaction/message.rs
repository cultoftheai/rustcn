//! Window tests of `Message` and `MessageGroup`.

use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, div, prelude::*, px};
use rustcn::{Message, MessageAlign, MessageGroup};

use crate::support::{measure, open_window};

fn part(name: &'static str, width: f32, height: f32) -> gpui::Div {
    div()
        .debug_selector(move || name.into())
        .w(px(width))
        .h(px(height))
}

fn render(
    cx: &mut TestAppContext,
    build: impl Fn() -> Message + 'static,
) -> &mut VisualTestContext {
    open_window(cx, move |_, _| {
        div().w(px(300.)).child(build()).into_any_element()
    })
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("element was not rendered")
}

fn with_avatar(align: MessageAlign) -> Message {
    Message::new()
        .align(align)
        .avatar(part("avatar", 32., 32.))
        .child(part("body", 100., 20.))
}

fn with_header_and_footer(align: MessageAlign) -> Message {
    Message::new()
        .align(align)
        .header(part("header", 20., 16.))
        .child(part("body", 100., 20.))
        .footer(part("footer", 20., 16.))
}

#[gpui::test]
fn start_message_puts_avatar_first(cx: &mut TestAppContext) {
    let cx = render(cx, || with_avatar(MessageAlign::Start));
    assert_eq!(bounds(cx, "avatar").left(), px(0.));
    assert_eq!(bounds(cx, "body").left(), px(40.));
}

#[gpui::test]
fn end_message_puts_avatar_at_the_end(cx: &mut TestAppContext) {
    let cx = render(cx, || with_avatar(MessageAlign::End));
    assert_eq!(bounds(cx, "avatar").right(), px(300.));
    assert_eq!(bounds(cx, "body").right(), px(260.));
}

#[gpui::test]
fn end_message_aligns_content_to_the_end(cx: &mut TestAppContext) {
    let cx = render(cx, || with_header_and_footer(MessageAlign::End));
    assert_eq!(bounds(cx, "body").right(), px(300.));
    assert_eq!(bounds(cx, "header").right(), px(288.));
    assert_eq!(bounds(cx, "footer").right(), px(288.));
}

#[gpui::test]
fn avatar_sits_at_the_bottom_of_the_row(cx: &mut TestAppContext) {
    let cx = render(cx, || {
        Message::new()
            .avatar(part("avatar", 32., 32.))
            .child(part("body", 100., 60.))
    });
    let avatar = bounds(cx, "avatar");
    assert_eq!((avatar.top(), avatar.bottom()), (px(28.), px(60.)));
}

#[gpui::test]
fn avatar_rises_32px_when_the_message_has_a_footer(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "message".into())
            .w(px(300.))
            .child(
                Message::new()
                    .avatar(part("avatar", 32., 32.))
                    .child(part("body", 100., 60.))
                    .footer(part("footer", 20., 16.)),
            )
            .into_any_element()
    });
    assert_eq!(bounds(cx, "message").size.height, px(86.));
    assert_eq!(bounds(cx, "avatar").bottom(), px(54.));
}

#[gpui::test]
fn empty_avatar_reserves_32px(cx: &mut TestAppContext) {
    let cx = render(cx, || {
        Message::new().avatar(div()).child(part("body", 100., 20.))
    });
    assert_eq!(bounds(cx, "body").left(), px(40.));
}

#[gpui::test]
fn content_stacks_header_body_and_footer_10px_apart(cx: &mut TestAppContext) {
    let cx = render(cx, || with_header_and_footer(MessageAlign::Start));
    let (header, body, footer) = (
        bounds(cx, "header"),
        bounds(cx, "body"),
        bounds(cx, "footer"),
    );
    assert_eq!(body.top(), header.bottom() + px(10.));
    assert_eq!(footer.top(), body.bottom() + px(10.));
}

#[gpui::test]
fn header_and_footer_have_12px_side_padding(cx: &mut TestAppContext) {
    let cx = render(cx, || with_header_and_footer(MessageAlign::Start));
    assert_eq!(bounds(cx, "header").left(), px(12.));
    assert_eq!(bounds(cx, "footer").left(), px(12.));
}

#[gpui::test]
fn group_stacks_messages_8px_apart(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        let message = || Message::new().child(div().w(px(100.)).h(px(20.)));
        MessageGroup::new()
            .child(message())
            .child(message())
            .into_any_element()
    });
    assert_eq!(size.height, px(48.));
}
