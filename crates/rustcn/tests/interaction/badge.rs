//! Window tests of `Badge`.

use gpui::{TestAppContext, prelude::*, px, rgb, size};
use rustcn::{Badge, IconName, Spinner};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn badge_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "badge",
            Badge::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Open Link"),
        )
        .into_any_element()
    });
    click(cx, "badge");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn badge_is_20px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || Badge::new().child("Badge").into_any_element());
    assert_eq!(size.height, px(20.));
}

#[gpui::test]
fn badge_with_custom_text_color_keeps_its_text_size(cx: &mut TestAppContext) {
    let plain = measure(cx, || Badge::new().child("Blue").into_any_element());
    let colored = measure(cx, || {
        Badge::new()
            .text_color(rgb(0x1447e6))
            .child("Blue")
            .into_any_element()
    });
    assert_eq!(colored, plain);
}

#[gpui::test]
fn badge_with_only_a_start_icon_is_28px_wide(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Badge::new()
            .icon_start(IconName::BadgeCheck)
            .into_any_element()
    });
    assert_eq!(measured, size(px(28.), px(20.)));
}

#[gpui::test]
fn badge_with_only_a_start_spinner_is_28px_wide(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Badge::new()
            .spinner_start(Spinner::new())
            .into_any_element()
    });
    assert_eq!(measured, size(px(28.), px(20.)));
}
