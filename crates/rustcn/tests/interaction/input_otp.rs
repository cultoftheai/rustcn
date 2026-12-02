//! Window tests of `InputOtp`.

use gpui::{
    ClipboardItem, Entity, Focusable, TestAppContext, VisualTestContext, div, prelude::*, px,
};
use rustcn::{
    InputOtp, InputOtpEvent, InputOtpGroup, InputOtpPattern, InputOtpSeparator, InputOtpSlot,
    InputOtpState,
};

use crate::support::{Log, click, measure, open_window, target};

/// A group of the slots `indexes`.
fn group(indexes: std::ops::Range<usize>) -> InputOtpGroup {
    InputOtpGroup::new().children(indexes.map(|ix| InputOtpSlot::new().index(ix)))
}

/// A window with `build(state)` in the target `"otp"`, and an empty box `"outside"` below.
fn otp_window<'a>(
    cx: &'a mut TestAppContext,
    state: &Entity<InputOtpState>,
    build: impl Fn(InputOtp) -> InputOtp + 'static,
) -> &'a mut VisualTestContext {
    let state = state.clone();
    open_window(cx, move |_, _| {
        let otp = InputOtp::new().state(&state).child(group(0..6));
        div()
            .flex()
            .flex_col()
            .child(target("otp", build(otp)))
            .child(target("outside", div().size_full()))
            .into_any_element()
    })
}

fn value(cx: &mut VisualTestContext, state: &Entity<InputOtpState>) -> String {
    cx.update(|_, cx| state.read(cx).value().to_string())
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputOtpState>) -> bool {
    cx.update(|window, cx| state.read(cx).focus_handle(cx).is_focused(window))
}

fn change_log(cx: &mut VisualTestContext, state: &Entity<InputOtpState>) -> Log<InputOtpEvent> {
    let events: Log<InputOtpEvent> = Log::default();
    let log = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(state, move |_, event: &InputOtpEvent, _| {
            log.borrow_mut().push(*event)
        })
        .detach()
    });
    events
}

#[gpui::test]
fn slot_is_32px_square(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        InputOtp::new()
            .child(InputOtpGroup::new().child(InputOtpSlot::new()))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(32.), px(32.)));
}

#[gpui::test]
fn separated_input_otp_is_224px_wide(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        InputOtp::new()
            .child(group(0..3))
            .child(InputOtpSeparator::new())
            .child(group(3..6))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(224.), px(32.)));
}

#[gpui::test]
fn styled_slot_overrides_its_size(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        InputOtp::new()
            .child(InputOtpGroup::new().child(InputOtpSlot::new().h(px(48.)).w(px(44.))))
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(44.), px(48.)));
}

#[gpui::test]
fn typing_fills_slots_and_emits_change(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp);
    let events = change_log(cx, &state);
    click(cx, "otp");
    cx.simulate_input("12");
    assert_eq!(value(cx, &state), "12");
    assert_eq!(*events.borrow(), vec![InputOtpEvent::Change; 2]);
}

#[gpui::test]
fn backspace_removes_the_last_character(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp);
    click(cx, "otp");
    cx.simulate_input("12");
    let events = change_log(cx, &state);
    cx.simulate_keystrokes("backspace");
    assert_eq!(value(cx, &state), "1");
    cx.simulate_keystrokes("backspace backspace");
    assert_eq!(value(cx, &state), "");
    assert_eq!(*events.borrow(), vec![InputOtpEvent::Change; 2]);
}

#[gpui::test]
fn paste_inserts_the_clipboard_code(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp.pattern(InputOtpPattern::Digits));
    cx.write_to_clipboard(ClipboardItem::new_string(" 123456 ".into()));
    click(cx, "otp");
    cx.simulate_keystrokes("secondary-v");
    assert_eq!(value(cx, &state), "123456");
}

#[gpui::test]
fn click_focuses_and_click_outside_blurs(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp);
    click(cx, "otp");
    assert!(is_focused(cx, &state));
    click(cx, "outside");
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn typing_ignores_characters_the_pattern_refuses(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp.pattern(InputOtpPattern::Digits));
    let events = change_log(cx, &state);
    click(cx, "otp");
    cx.simulate_input("a");
    cx.simulate_input("1");
    assert_eq!(value(cx, &state), "1");
    assert_eq!(*events.borrow(), vec![InputOtpEvent::Change]);
}

#[gpui::test]
fn disabled_input_otp_ignores_clicks_and_typing(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp.disabled(true));
    let events = change_log(cx, &state);
    click(cx, "otp");
    cx.simulate_input("1");
    assert_eq!(value(cx, &state), "");
    assert!(!is_focused(cx, &state));
    assert!(events.borrow().is_empty());
}

#[gpui::test]
fn set_value_shows_without_change_event(cx: &mut TestAppContext) {
    let state = cx.new(InputOtpState::new);
    let cx = otp_window(cx, &state, |otp| otp);
    let events = change_log(cx, &state);
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_value("42", cx)));
    assert_eq!(value(cx, &state), "42");
    assert!(events.borrow().is_empty());
    click(cx, "otp");
    cx.simulate_input("1");
    assert_eq!(value(cx, &state), "421");
}
