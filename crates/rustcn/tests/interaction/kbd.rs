//! Window tests of `Kbd` and `KbdGroup`.

use gpui::{TestAppContext, prelude::*, px, size};
use rustcn::{Button, Kbd, KbdGroup};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn kbd_is_20px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || Kbd::new().child("Ctrl").into_any_element());
    assert_eq!(size.height, px(20.));
}

#[gpui::test]
fn single_character_kbd_is_20px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || Kbd::new().child("K").into_any_element());
    assert_eq!(measured, size(px(20.), px(20.)));
}

#[gpui::test]
fn kbd_group_spaces_keys_4px_apart(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        KbdGroup::new()
            .child(Kbd::new().child("K"))
            .child(Kbd::new().child("K"))
            .into_any_element()
    });
    assert_eq!(measured, size(px(44.), px(20.)));
}

#[gpui::test]
fn kbd_style_overrides_base(cx: &mut TestAppContext) {
    let size = measure(cx, || Kbd::new().h(px(24.)).child("K").into_any_element());
    assert_eq!(size.height, px(24.));
}

#[gpui::test]
fn clicking_kbd_inside_button_clicks_button(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            Button::new()
                .id("button")
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child(Kbd::new().child("K")),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert_eq!(clicks.borrow().len(), 1);
}
