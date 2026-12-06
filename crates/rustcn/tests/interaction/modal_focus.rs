//! Focus checks shared by the modal overlays: `Dialog`, `AlertDialog`, `Sheet` and `Drawer`.

use std::{cell::Cell, rc::Rc};

use gpui::{AnyElement, Entity, Focusable, TestAppContext, VisualTestContext, div, prelude::*};
use rustcn::{Input, InputState};

use crate::support::{open_window, rerender};

/// Builds a modal from its `open` flag and two fields to place inside it.
pub(crate) type BuildModal = dyn Fn(bool, AnyElement, AnyElement) -> AnyElement;

/// Opens the modal over a focused page input and checks that focus moves to its first field,
/// that Tab and Shift-Tab cycle between its two fields only, and that closing it gives focus
/// back to the page input.
pub(crate) fn assert_modal_traps_focus(cx: &mut TestAppContext, build: Box<BuildModal>) {
    let page = cx.new(InputState::new);
    let first = cx.new(InputState::new);
    let second = cx.new(InputState::new);
    let open = Rc::new(Cell::new(false));
    let (flag, states) = (open.clone(), (page.clone(), first.clone(), second.clone()));
    let cx = open_window(cx, move |_, _| {
        let (page, first, second) = &states;
        div()
            .child(Input::new().state(page))
            .child(build(
                flag.get(),
                Input::new().state(first).into_any_element(),
                Input::new().state(second).into_any_element(),
            ))
            .into_any_element()
    });
    focus(cx, &page);

    open.set(true);
    rerender(cx);
    assert!(is_focused(cx, &first), "opening focuses the first field");

    cx.simulate_keystrokes("tab");
    assert!(is_focused(cx, &second), "tab moves to the second field");
    cx.simulate_keystrokes("tab");
    assert!(is_focused(cx, &first), "tab wraps to the first field");
    cx.simulate_keystrokes("shift-tab");
    assert!(is_focused(cx, &second), "shift-tab wraps to the last field");
    cx.simulate_keystrokes("shift-tab");
    assert!(is_focused(cx, &first), "shift-tab moves to the first field");

    open.set(false);
    rerender(cx);
    assert!(is_focused(cx, &page), "closing restores the page focus");
}

fn focus(cx: &mut VisualTestContext, state: &Entity<InputState>) {
    cx.update(|window, cx| window.focus(&state.read(cx).focus_handle(cx)));
    cx.run_until_parked();
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.read(cx).focus_handle(cx).is_focused(window))
}
