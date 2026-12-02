//! Window tests of `Progress`.

use gpui::{TestAppContext, prelude::*, px};
use rustcn::Progress;

use crate::support::measure;

#[gpui::test]
fn progress_without_label_is_4px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || Progress::new().value(33.).into_any_element());
    assert_eq!(size.height, px(4.));
}

#[gpui::test]
fn label_sits_12px_above_the_track(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Progress::new()
            .value(56.)
            .label("Upload progress")
            .into_any_element()
    });
    assert_eq!(size.height, px(36.));
}

#[gpui::test]
fn show_value_alone_adds_the_value_row(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Progress::new()
            .value(56.)
            .show_value(true)
            .into_any_element()
    });
    assert_eq!(size.height, px(36.));
}
