//! Window tests of `Marker`.

use gpui::{TestAppContext, div, prelude::*, px, size};
use rustcn::{Icon, IconName, Marker, MarkerVariant};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn default_marker_is_one_20px_row(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        div()
            .w(px(240.))
            .child(Marker::new().child("Explored 4 files"))
            .into_any_element()
    });
    assert_eq!(measured, size(px(240.), px(20.)));
}

#[gpui::test]
fn empty_marker_is_16px_high(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        div().w(px(240.)).child(Marker::new()).into_any_element()
    });
    assert_eq!(measured.height, px(16.));
}

#[gpui::test]
fn border_marker_is_29px_high(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        div()
            .w(px(240.))
            .child(
                Marker::new()
                    .variant(MarkerVariant::Border)
                    .child("Explored 4 files"),
            )
            .into_any_element()
    });
    assert_eq!(measured.height, px(29.));
}

#[gpui::test]
fn icon_slot_is_16px_high(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        div()
            .w(px(240.))
            .child(Marker::new().icon(div().size(px(30.))))
            .into_any_element()
    });
    assert_eq!(measured.height, px(16.));
}

#[gpui::test]
fn long_content_wraps_in_a_narrow_marker(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        div()
            .w(px(120.))
            .child(
                Marker::new()
                    .icon(Icon::new(IconName::GitBranch))
                    .child("Switched to a new branch called release-candidate"),
            )
            .into_any_element()
    });
    assert_eq!(measured.width, px(120.));
    assert!(measured.height > px(20.), "{measured:?}");
}

#[gpui::test]
fn column_marker_stacks_icon_above_content(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        div()
            .w(px(240.))
            .child(
                Marker::new()
                    .flex_col()
                    .icon(Icon::new(IconName::BookOpenCheck))
                    .child("Syncing completed"),
            )
            .into_any_element()
    });
    assert_eq!(measured.height, px(44.));
}

#[gpui::test]
fn marker_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "marker",
            Marker::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Revert"),
        )
        .into_any_element()
    });
    click(cx, "marker");
    assert_eq!(clicks.borrow().len(), 1);
}
