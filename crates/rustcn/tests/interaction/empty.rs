//! Window tests of `Empty`.

use gpui::{TestAppContext, div, prelude::*, px};
use rustcn::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
    Icon, IconName,
};

use crate::support::measure;

const LONG: &str =
    "You haven't created any projects yet. Get started by creating your first project.";

#[gpui::test]
fn empty_pads_and_stacks_children(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Empty::new()
            .child(div().size(px(10.)))
            .child(div().size(px(10.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(84.));
}

#[gpui::test]
fn header_is_at_most_384px_wide(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        EmptyHeader::new()
            .child(EmptyDescription::new().child(LONG))
            .into_any_element()
    });
    assert_eq!(size.width, px(384.));
    assert!(size.height > px(22.75), "{:?}", size.height);
}

/// The measured box includes the 8px bottom margin of the media.
#[gpui::test]
fn default_media_hugs_its_child(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        EmptyMedia::new()
            .child(div().size(px(48.)))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(48.), px(56.)));
}

/// The measured box includes the 8px bottom margin of the media.
#[gpui::test]
fn icon_media_is_32px_square(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        EmptyMedia::new()
            .variant(EmptyMediaVariant::Icon)
            .child(Icon::new(IconName::FolderCode))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(32.), px(40.)));
}

#[gpui::test]
fn media_keeps_8px_below_it(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        EmptyHeader::new()
            .child(EmptyMedia::new().child(div().size(px(32.))))
            .child(div().h(px(10.)))
            .into_any_element()
    });
    assert_eq!(size.height, px(58.));
}

#[gpui::test]
fn title_line_is_20px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || EmptyTitle::new().child("No data").into_any_element());
    assert_eq!(size.height, px(20.));
}

/// GPUI rounds the 22.75px line to whole pixels.
#[gpui::test]
fn description_line_is_22_75px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        EmptyDescription::new()
            .child("No data found")
            .into_any_element()
    });
    assert_eq!(size.height, px(23.));
}

#[gpui::test]
fn content_stacks_children_10px_apart(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        EmptyContent::new()
            .child(div().w(px(600.)).h(px(10.)))
            .child(div().h(px(10.)))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(384.), px(30.)));
}
