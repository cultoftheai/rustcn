//! The open and close lifecycle of a modal dialog ([`AlertDialog`](super::AlertDialog) and
//! [`Dialog`](crate::Dialog)): focus, and the fade in and out.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, ElementId, Entity, FocusHandle, Task,
    Window, prelude::*,
};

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
