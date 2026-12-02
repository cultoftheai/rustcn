//! Window tests of `Textarea`.

use gpui::{
    Entity, Focusable, Modifiers, MouseButton, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{Input, InputState, Textarea, TextareaEvent, TextareaState};

use crate::support::{Log, click, measure, open_window, rerender, target};

fn new_state(cx: &mut TestAppContext) -> Entity<TextareaState> {
    cx.new(TextareaState::new)
}

/// A window with `build(state)` in a 200px wide box `"textarea"`, and an empty box
/// `"outside"` below.
fn textarea_window<'a>(
    cx: &'a mut TestAppContext,
    state: &Entity<TextareaState>,
    build: impl Fn(Textarea) -> Textarea + 'static,
) -> &'a mut VisualTestContext {
    let state = state.clone();
    open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| "textarea".into())
                    .w(px(200.))
                    .child(build(Textarea::new().state(&state))),
            )
            .child(target("outside", div().size_full()))
            .into_any_element()
    })
}

fn text(cx: &mut VisualTestContext, state: &Entity<TextareaState>) -> String {
    cx.update(|_, cx| state.read(cx).text().to_string())
}

fn set_text(cx: &mut VisualTestContext, state: &Entity<TextareaState>, text: &'static str) {
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text(text, cx)));
    rerender(cx);
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<TextareaState>) -> bool {
    cx.update(|window, cx| state.read(cx).focus_handle(cx).is_focused(window))
}

fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

fn change_log(cx: &mut VisualTestContext, state: &Entity<TextareaState>) -> Log<TextareaEvent> {
    let events: Log<TextareaEvent> = Log::default();
    let log = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(state, move |_, event: &TextareaEvent, _| {
            log.borrow_mut().push(*event)
        })
        .detach()
    });
    events
}

/// The window point 2px right of the left edge of the lines (1px border, 10px padding), at
/// the middle of the row `row` (1px border, 8px padding, 20px rows).
fn row_start(cx: &mut VisualTestContext, row: usize) -> gpui::Point<gpui::Pixels> {
    let bounds = cx
        .debug_bounds("textarea")
        .expect("textarea was not rendered");
    point(
        bounds.left() + px(13.),
        bounds.top() + px(19.) + px(20.) * row as f32,
    )
}

fn measure_with_text(cx: &mut TestAppContext, text: String) -> gpui::Size<gpui::Pixels> {
    let state = new_state(cx);
    cx.update(|cx| state.update(cx, |state, cx| state.set_text(text, cx)));
    measure(cx, move || {
        Textarea::new().state(&state).w(px(200.)).into_any_element()
    })
}

#[gpui::test]
fn empty_textarea_is_64px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || Textarea::new().w(px(200.)).into_any_element());
    assert_eq!(size.height, px(64.));
    assert_eq!(size.width, px(200.));
}

#[gpui::test]
fn textarea_grows_one_line_per_line_of_text(cx: &mut TestAppContext) {
    assert_eq!(measure_with_text(cx, "a\nb\nc\nd".into()).height, px(98.));
    assert_eq!(measure_with_text(cx, "a\nb\nc\n".into()).height, px(98.));
}

#[gpui::test]
fn long_text_wraps_inside_the_textarea(cx: &mut TestAppContext) {
    let height = measure_with_text(cx, "word ".repeat(40)).height;
    assert!(height > px(64.), "{height:?}");
    let rows = (height - px(18.)) / px(20.);
    assert_eq!(rows, rows.round(), "{height:?}");
}

#[gpui::test]
fn typing_inserts_text_and_emits_change(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    let events = change_log(cx, &state);
    click(cx, "textarea");
    cx.simulate_input("abc");
    assert_eq!(text(cx, &state), "abc");
    assert_eq!(*events.borrow(), vec![TextareaEvent::Change; 3]);
}

#[gpui::test]
fn enter_inserts_a_new_line(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    let events = change_log(cx, &state);
    click(cx, "textarea");
    cx.simulate_input("a");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("b");
    assert_eq!(text(cx, &state), "a\nb");
    assert_eq!(*events.borrow(), vec![TextareaEvent::Change; 3]);
}

#[gpui::test]
fn enter_with_submit_on_enter_emits_submit(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea.submit_on_enter(true));
    let events = change_log(cx, &state);
    click(cx, "textarea");
    cx.simulate_input("hi");
    cx.simulate_keystrokes("enter");
    assert_eq!(text(cx, &state), "hi");
    assert_eq!(events.borrow().last(), Some(&TextareaEvent::Submit));
}

#[gpui::test]
fn shift_enter_inserts_a_new_line(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea.submit_on_enter(true));
    let events = change_log(cx, &state);
    click(cx, "textarea");
    cx.simulate_input("a");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("b");
    assert_eq!(text(cx, &state), "a\nb");
    assert!(!events.borrow().contains(&TextareaEvent::Submit));
}

#[gpui::test]
fn cut_and_paste_keep_new_lines(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    set_text(cx, &state, "a\nb");
    click(cx, "textarea");
    cx.simulate_keystrokes("secondary-a secondary-x");
    assert_eq!(text(cx, &state), "");
    assert_eq!(clipboard(cx).as_deref(), Some("a\nb"));
    cx.simulate_keystrokes("secondary-v");
    assert_eq!(text(cx, &state), "a\nb");
}

#[gpui::test]
fn select_all_then_typing_replaces_the_text(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    set_text(cx, &state, "hello\nworld");
    click(cx, "textarea");
    cx.simulate_keystrokes("secondary-a");
    cx.simulate_input("x");
    assert_eq!(text(cx, &state), "x");
}

#[gpui::test]
fn up_and_down_move_the_caret_between_lines(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    set_text(cx, &state, "abc\nabc");
    click(cx, "textarea");
    cx.simulate_keystrokes("down up");
    cx.simulate_input("!");
    assert_eq!(text(cx, &state), "abc!\nabc");
    cx.simulate_keystrokes("up");
    cx.simulate_input("?");
    assert_eq!(text(cx, &state), "?abc!\nabc");
    cx.simulate_keystrokes("down down");
    cx.simulate_input(".");
    assert_eq!(text(cx, &state), "?abc!\nabc.");
}

#[gpui::test]
fn click_on_the_second_line_places_the_caret_there(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    set_text(cx, &state, "a\nb");
    let position = row_start(cx, 1);
    cx.simulate_click(position, Modifiers::none());
    cx.simulate_input("!");
    assert_eq!(text(cx, &state), "a\n!b");
}

#[gpui::test]
fn drag_selects_across_lines(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    set_text(cx, &state, "ab\ncd");
    let start = row_start(cx, 0);
    let bounds = cx
        .debug_bounds("textarea")
        .expect("textarea was not rendered");
    let end = point(bounds.right() - px(13.), row_start(cx, 1).y);
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    cx.simulate_keystrokes("secondary-c");
    assert_eq!(clipboard(cx).as_deref(), Some("ab\ncd"));
}

#[gpui::test]
fn tab_moves_focus_out_of_the_textarea(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let input = cx.new(InputState::new);
    let (a, b) = (state.clone(), input.clone());
    let cx = open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .debug_selector(|| "textarea".into())
                    .w(px(200.))
                    .child(Textarea::new().state(&a)),
            )
            .child(target("input", Input::new().state(&b)))
            .into_any_element()
    });
    click(cx, "textarea");
    cx.simulate_keystrokes("tab");
    assert!(cx.update(|window, cx| input.read(cx).focus_handle(cx).is_focused(window)));
    cx.simulate_keystrokes("shift-tab");
    assert!(is_focused(cx, &state));
    assert_eq!(text(cx, &state), "");
}

#[gpui::test]
fn mouse_down_outside_blurs_textarea(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    click(cx, "textarea");
    assert!(is_focused(cx, &state));
    click(cx, "outside");
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn set_text_replaces_text_without_change_event(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea);
    let events = change_log(cx, &state);
    click(cx, "textarea");
    cx.simulate_input("ab");
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("Hello\nthere", cx)));
    assert_eq!(text(cx, &state), "Hello\nthere");
    assert_eq!(events.borrow().len(), 2);
    cx.simulate_input("!");
    assert_eq!(text(cx, &state), "Hello\nthere!");
}

#[gpui::test]
fn disabled_textarea_ignores_clicks_and_typing(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = textarea_window(cx, &state, |textarea| textarea.disabled(true));
    click(cx, "textarea");
    cx.simulate_input("a");
    cx.simulate_keystrokes("enter");
    assert_eq!(text(cx, &state), "");
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn textarea_without_state_keeps_text_between_frames(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "textarea".into())
            .w(px(200.))
            .child(Textarea::new().id("own"))
            .into_any_element()
    });
    click(cx, "textarea");
    cx.simulate_input("ab");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("c");
    rerender(cx);
    cx.simulate_keystrokes("secondary-a secondary-c");
    assert_eq!(clipboard(cx).as_deref(), Some("ab\nc"));
}
