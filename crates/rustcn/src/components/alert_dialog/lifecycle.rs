//! The open and close lifecycle of a modal dialog ([`AlertDialog`](super::AlertDialog) and
//! [`Dialog`](crate::Dialog)): focus, and the fade in and out.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, ElementId, Entity, FocusHandle,
    KeyBinding, Task, Window, prelude::*,
};

use crate::components::input::{FocusNext, FocusPrevious};

/// How long the dialog fades in and out.
const FADE: Duration = Duration::from_millis(100);

/// Visibility of a dialog: the fade-out keeps the dialog for 100ms after it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Closed,
    Open,
    Closing,
}

/// The phase after a render with `open`: a closing dialog stays until its timer ends it.
fn next_phase(phase: Phase, open: bool) -> Phase {
    match (open, phase) {
        (true, _) => Phase::Open,
        (false, Phase::Closed) => Phase::Closed,
        (false, _) => Phase::Closing,
    }
}

/// State kept while the dialog is in the element tree.
pub(crate) struct DialogState {
    pub(crate) handle: FocusHandle,
    restore: Option<FocusHandle>,
    phase: Phase,
    closing: Option<Task<()>>,
}

impl DialogState {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            handle: cx.focus_handle(),
            restore: None,
            phase: Phase::Closed,
            closing: None,
        }
    }
}

pub(crate) fn sync_phase(
    state: &Entity<DialogState>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> Phase {
    let current = state.read(cx).phase;
    let next = next_phase(current, open);
    if next != current {
        enter(state, next, window, cx);
    }
    next
}

fn enter(state: &Entity<DialogState>, phase: Phase, window: &mut Window, cx: &mut App) {
    match phase {
        Phase::Open => open(state, window, cx),
        Phase::Closing => close(state, window, cx),
        Phase::Closed => {}
    }
}

fn open(state: &Entity<DialogState>, window: &mut Window, cx: &mut App) {
    let restore = window.focused(cx);
    let handle = state.read(cx).handle.clone();
    window.focus(&handle);
    window.defer(cx, move |window, cx| {
        if handle.is_focused(window) {
            focus_first(&handle, window, cx);
        }
    });
    state.update(cx, |state, _| {
        state.restore = restore;
        state.closing = None;
        state.phase = Phase::Open;
    });
}

fn close(state: &Entity<DialogState>, window: &mut Window, cx: &mut App) {
    let restore = state.update(cx, |state, _| state.restore.take());
    if let Some(restore) = restore {
        window.focus(&restore);
    }
    let timer = window.spawn(cx, {
        let state = state.clone();
        async move |cx| {
            cx.background_executor().timer(FADE).await;
            state
                .update(cx, |state, cx| {
                    state.phase = Phase::Closed;
                    cx.notify();
                })
                .ok();
        }
    });
    state.update(cx, |state, _| {
        state.closing = Some(timer);
        state.phase = Phase::Closing;
    });
}

/// Binds Tab and Shift-Tab inside the panel of a modal with the key context `context`, so they
/// move focus even when no field of the panel has it.
pub(crate) fn tab_bindings(context: &'static str) -> [KeyBinding; 2] {
    [
        KeyBinding::new("tab", FocusNext, Some(context)),
        KeyBinding::new("shift-tab", FocusPrevious, Some(context)),
    ]
}

/// Makes `panel` the focus scope of an open modal: it tracks `handle`, and Tab and Shift-Tab
/// cycle through the tab stops inside it instead of leaving it.
pub(crate) fn trap_focus<E: InteractiveElement>(panel: E, handle: &FocusHandle) -> E {
    let (next, previous) = (handle.clone(), handle.clone());
    panel
        .track_focus(handle)
        .capture_action(move |_: &FocusNext, window, cx| {
            cx.stop_propagation();
            focus_next(&next, window, cx);
        })
        .capture_action(move |_: &FocusPrevious, window, cx| {
            cx.stop_propagation();
            focus_previous(&previous, window, cx);
        })
}

/// Focuses the first tab stop inside the panel of `handle`, or the panel when it has none. The
/// panel is not a tab stop itself, and it comes before its children in the tab order.
fn focus_first(handle: &FocusHandle, window: &mut Window, cx: &App) {
    window.focus(handle);
    window.focus_next();
    if !handle.contains_focused(window, cx) {
        window.focus(handle);
    }
}

/// Focuses the last tab stop inside the panel of `handle`, or the panel when it has none. The
/// modal paints last, so its last tab stop is the last one of the window.
fn focus_last(handle: &FocusHandle, window: &mut Window, cx: &App) {
    window.blur();
    window.focus_prev();
    if !handle.contains_focused(window, cx) {
        window.focus(handle);
    }
}

fn focus_next(handle: &FocusHandle, window: &mut Window, cx: &App) {
    window.focus_next();
    if !handle.contains_focused(window, cx) {
        focus_first(handle, window, cx);
    }
}

fn focus_previous(handle: &FocusHandle, window: &mut Window, cx: &App) {
    window.focus_prev();
    if !handle.contains_focused(window, cx) {
        focus_last(handle, window, cx);
    }
}

pub(crate) fn fade(id: &ElementId, backdrop: Div, phase: Phase) -> AnyElement {
    match phase {
        Phase::Closing => backdrop
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-out".into()),
                Animation::new(FADE),
                |backdrop, delta| backdrop.opacity(1. - delta),
            )
            .into_any_element(),
        _ => backdrop
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-in".into()),
                Animation::new(FADE),
                |backdrop, delta| backdrop.opacity(delta),
            )
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_follows_open() {
        assert_eq!(next_phase(Phase::Closed, true), Phase::Open);
        assert_eq!(next_phase(Phase::Open, true), Phase::Open);
        assert_eq!(next_phase(Phase::Closing, true), Phase::Open);
        assert_eq!(next_phase(Phase::Open, false), Phase::Closing);
        assert_eq!(next_phase(Phase::Closing, false), Phase::Closing);
        assert_eq!(next_phase(Phase::Closed, false), Phase::Closed);
    }
}
