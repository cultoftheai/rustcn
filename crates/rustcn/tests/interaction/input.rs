//! Window tests of `Input`.

use gpui::{
    Entity, Focusable, Modifiers, TestAppContext, VisualTestContext, div, point, prelude::*, px,
};
use rustcn::{Input, InputEvent, InputState, InputType};

use crate::support::{Log, click, measure, multi_click, open_window, rerender, target};

fn new_state(cx: &mut TestAppContext) -> Entity<InputState> {
    cx.new(InputState::new)
}

/// A window with `build(state)` in the target `"input"`, and an empty box `"outside"` below.
fn input_window<'a>(
    cx: &'a mut TestAppContext,
    state: &Entity<InputState>,
    build: impl Fn(Input) -> Input + 'static,
) -> &'a mut VisualTestContext {
    let state = state.clone();
    open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(target("input", build(Input::new().state(&state))))
            .child(target("outside", div().size_full()))
            .into_any_element()
    })
}

fn text(cx: &mut VisualTestContext, state: &Entity<InputState>) -> String {
    cx.update(|_, cx| state.read(cx).text().to_string())
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.read(cx).focus_handle(cx).is_focused(window))
}

fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

fn change_log(cx: &mut VisualTestContext, state: &Entity<InputState>) -> Log<InputEvent> {
    let events: Log<InputEvent> = Log::default();
    let log = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(state, move |_, event: &InputEvent, _| {
            log.borrow_mut().push(*event)
        })
        .detach()
    });
    events
}

/// Sets the text of a window from `input_window`, then clicks `click_count` times inside its
/// first letters and types `x`. Returns the text.
fn click_inside_first_word_and_type(
    cx: &mut TestAppContext,
    input_type: InputType,
    click_count: usize,
) -> String {
    let state = new_state(cx);
    let cx = input_window(cx, &state, move |input| input.input_type(input_type));
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("hello world", cx)));
    rerender(cx);
    let bounds = cx.debug_bounds("input").expect("input was not rendered");
    multi_click(
        cx,
        point(bounds.left() + px(16.), bounds.center().y),
        click_count,
    );
    cx.simulate_input("x");
    text(cx, &state)
}

#[gpui::test]
fn input_keeps_its_text_left_in_a_centered_parent(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let input_state = state.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .text_center()
            .child(target("input", Input::new().state(&input_state)))
            .into_any_element()
    });
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("hi", cx)));
    rerender(cx);
    let bounds = cx.debug_bounds("input").expect("input was not rendered");
    multi_click(cx, point(bounds.left() + px(19.), bounds.center().y), 1);
    cx.simulate_input("x");
    assert_eq!(text(cx, &state), "hxi");
}

#[gpui::test]
fn double_click_selects_the_word_under_the_pointer(cx: &mut TestAppContext) {
    assert_eq!(
        click_inside_first_word_and_type(cx, InputType::Text, 2),
        "x world"
    );
}

#[gpui::test]
fn triple_click_selects_the_whole_text(cx: &mut TestAppContext) {
    assert_eq!(
        click_inside_first_word_and_type(cx, InputType::Text, 3),
        "x"
    );
}

#[gpui::test]
fn double_click_in_a_password_selects_the_whole_text(cx: &mut TestAppContext) {
    assert_eq!(
        click_inside_first_word_and_type(cx, InputType::Password, 2),
        "x"
    );
}

#[gpui::test]
fn input_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || Input::new().into_any_element());
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn file_input_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Input::new().input_type(InputType::File).into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn disabled_file_input_opens_no_dialog(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| {
        input.input_type(InputType::File).disabled(true)
    });
    click(cx, "input");
    assert!(cx.update(|_, cx| state.read(cx).paths().is_empty()));
}

#[gpui::test]
fn styled_width_overrides_full_width(cx: &mut TestAppContext) {
    let size = measure(cx, || Input::new().w(px(120.)).into_any_element());
    assert_eq!(size.width, px(120.));
}

#[gpui::test]
fn typing_inserts_text_and_emits_change(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input);
    let events = change_log(cx, &state);
    click(cx, "input");
    cx.simulate_input("abc");
    assert_eq!(text(cx, &state), "abc");
    assert_eq!(*events.borrow(), vec![InputEvent::Change; 3]);
}

#[gpui::test]
fn select_all_then_typing_replaces_the_text(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input);
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("hello", cx)));
    click(cx, "input");
    cx.simulate_keystrokes("secondary-a");
    cx.simulate_input("x");
    assert_eq!(text(cx, &state), "x");
}

#[gpui::test]
fn cut_and_paste_use_the_clipboard(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input);
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("hello", cx)));
    click(cx, "input");
    cx.simulate_keystrokes("secondary-a secondary-x");
    assert_eq!(text(cx, &state), "");
    assert_eq!(clipboard(cx).as_deref(), Some("hello"));
    cx.simulate_keystrokes("secondary-v");
    assert_eq!(text(cx, &state), "hello");
}

#[gpui::test]
fn click_places_caret_at_nearest_index(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input);
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("hi", cx)));
    rerender(cx);
    let bounds = cx.debug_bounds("input").expect("input was not rendered");
    cx.simulate_click(
        point(bounds.left() + px(2.), bounds.center().y),
        Modifiers::none(),
    );
    cx.simulate_input("!");
    assert_eq!(text(cx, &state), "!hi");
    cx.simulate_click(
        point(bounds.right() - px(2.), bounds.center().y),
        Modifiers::none(),
    );
    cx.simulate_input("?");
    assert_eq!(text(cx, &state), "!hi?");
}

#[gpui::test]
fn tab_moves_focus_to_the_next_input(cx: &mut TestAppContext) {
    let (first, second) = (new_state(cx), new_state(cx));
    let (a, b) = (first.clone(), second.clone());
    let cx = open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(target("input", Input::new().state(&a)))
            .child(target("second", Input::new().state(&b)))
            .into_any_element()
    });
    click(cx, "input");
    cx.simulate_keystrokes("tab");
    assert!(is_focused(cx, &second));
    cx.simulate_keystrokes("shift-tab");
    assert!(is_focused(cx, &first));
}

#[gpui::test]
fn mouse_down_outside_blurs_input(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input);
    click(cx, "input");
    assert!(is_focused(cx, &state));
    click(cx, "outside");
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn password_input_does_not_copy_or_cut(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input.input_type(InputType::Password));
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("secret", cx)));
    click(cx, "input");
    cx.simulate_keystrokes("secondary-a secondary-c");
    assert_eq!(clipboard(cx), None);
    cx.simulate_keystrokes("secondary-x");
    assert_eq!(clipboard(cx), None);
    assert_eq!(text(cx, &state), "secret");
    cx.simulate_input("x");
    assert_eq!(text(cx, &state), "x");
}

#[gpui::test]
fn set_text_replaces_text_without_change_event(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input);
    let events = change_log(cx, &state);
    click(cx, "input");
    cx.simulate_input("ab");
    cx.update(|_, cx| state.update(cx, |state, cx| state.set_text("Jordan", cx)));
    assert_eq!(text(cx, &state), "Jordan");
    assert_eq!(events.borrow().len(), 2);
    cx.simulate_input("!");
    assert_eq!(text(cx, &state), "Jordan!");
}

#[gpui::test]
fn disabled_input_ignores_clicks_and_typing(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let cx = input_window(cx, &state, |input| input.disabled(true));
    click(cx, "input");
    cx.simulate_input("a");
    assert_eq!(text(cx, &state), "");
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn input_without_state_keeps_text_between_frames(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        target("input", Input::new().id("own")).into_any_element()
    });
    click(cx, "input");
    cx.simulate_input("ab");
    rerender(cx);
    cx.simulate_keystrokes("secondary-a secondary-c");
    assert_eq!(clipboard(cx).as_deref(), Some("ab"));
}
