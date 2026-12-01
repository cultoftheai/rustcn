//! Window tests of `Card`.

use gpui::{Div, TestAppContext, div, prelude::*, px};
use rustcn::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardSize, CardTitle,
};

use crate::support::measure;

fn block() -> Div {
    div().w(px(100.)).h(px(10.))
}

fn two_contents() -> Card {
    Card::new()
        .child(CardContent::new().child(block()))
        .child(CardContent::new().child(block()))
}

fn content_and_footer(content: CardContent) -> Card {
    Card::new()
        .child(content.child(block()))
        .child(CardFooter::new().child(block()))
}

#[gpui::test]
fn default_card_pads_16px(cx: &mut TestAppContext) {
    let size = measure(cx, || two_contents().into_any_element());
    assert_eq!((size.width, size.height), (px(132.), px(68.)));
}

#[gpui::test]
fn small_card_pads_12px(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        two_contents().size(CardSize::Small).into_any_element()
    });
    assert_eq!((size.width, size.height), (px(124.), px(56.)));
}

#[gpui::test]
fn custom_spacing_pads_card(cx: &mut TestAppContext) {
    let size = measure(cx, || two_contents().spacing(px(24.)).into_any_element());
    assert_eq!((size.width, size.height), (px(148.), px(92.)));
}

#[gpui::test]
fn header_stacks_title_and_description(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Card::new()
            .child(
                CardHeader::new()
                    .child(CardTitle::new().child(block()))
                    .child(CardDescription::new().child(block())),
            )
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(132.), px(56.)));
}

#[gpui::test]
fn header_action_takes_a_column_beside_title(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Card::new()
            .child(
                CardHeader::new()
                    .child(CardAction::new().child(div().w(px(40.)).h(px(30.))))
                    .child(CardTitle::new().child(block()))
                    .child(CardDescription::new().child(block())),
            )
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(176.), px(62.)));
}

#[gpui::test]
fn footer_removes_bottom_padding(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        content_and_footer(CardContent::new()).into_any_element()
    });
    assert_eq!((size.width, size.height), (px(132.), px(85.)));
}

#[gpui::test]
fn element_child_has_no_inset(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Card::new()
            .pt_0()
            .child(div().w(px(100.)).h(px(50.)))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(100.), px(66.)));
}

#[gpui::test]
fn negative_content_margin_removes_gap(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        content_and_footer(CardContent::new().mb(px(-16.))).into_any_element()
    });
    assert_eq!(size.height, px(69.));
}
