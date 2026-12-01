//! Window tests of `Typography`.

use gpui::{TestAppContext, prelude::*, px};
use rustcn::{Typography, TypographyVariant};

use crate::support::measure;

#[gpui::test]
fn h1_line_is_40px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Typography::new()
            .variant(TypographyVariant::H1)
            .child("Title")
            .into_any_element()
    });
    assert_eq!(size.height, px(40.));
}

#[gpui::test]
fn h2_is_45px_high_with_its_border(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Typography::new()
            .variant(TypographyVariant::H2)
            .child("Title")
            .into_any_element()
    });
    assert_eq!(size.height, px(45.));
}

#[gpui::test]
fn small_line_is_14px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Typography::new()
            .variant(TypographyVariant::Small)
            .child("Email address")
            .into_any_element()
    });
    assert_eq!(size.height, px(14.));
}

#[gpui::test]
fn inline_code_is_26px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Typography::new()
            .variant(TypographyVariant::InlineCode)
            .child("@radix-ui/react-alert-dialog")
            .into_any_element()
    });
    assert!((size.height - px(26.4)).abs() < px(0.5), "{size:?}");
}

#[gpui::test]
fn text_center_keeps_the_h1_size(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Typography::new()
            .variant(TypographyVariant::H1)
            .text_center()
            .child("Title")
            .into_any_element()
    });
    assert_eq!(size.height, px(40.));
}
