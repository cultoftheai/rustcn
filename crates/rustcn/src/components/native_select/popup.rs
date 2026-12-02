//! The open and close mechanism of the list of a [`NativeSelect`](super::NativeSelect): the
//! open flag, and the focus the list takes while it is open.

use gpui::{App, Context, Entity, FocusHandle, ScrollHandle, Window};

/// What happens to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PopupEvent {
    TriggerClicked,
    OptionChosen,
    Escape,
    ClickedOutside,
}

/// Whether the list is open after `event`: a click on the trigger toggles it, everything else
/// closes it.
fn next_open(open: bool, event: PopupEvent) -> bool {
    match event {
        PopupEvent::TriggerClicked => !open,
        PopupEvent::OptionChosen | PopupEvent::Escape | PopupEvent::ClickedOutside => false,
    }
}

/// State kept while the select is in the element tree.
pub(super) struct PopupState {
    pub(super) open: bool,
    pub(super) handle: FocusHandle,
    /// Scrolls the list of a calendar caption, which can be taller than the window.
    pub(super) scroll: ScrollHandle,
    restore: Option<FocusHandle>,
}

impl PopupState {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            handle: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            restore: None,
        }
    }
}

/// Opens or closes the list after `event`.
pub(super) fn send(
    state: &Entity<PopupState>,
    event: PopupEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let current = state.read(cx).open;
    match (current, next_open(current, event)) {
        (false, true) => open(state, window, cx),
        (true, false) => close(state, window, cx),
        _ => {}
    }
}

/// Remembers the focused element, focuses the list and opens it.
pub(super) fn open(state: &Entity<PopupState>, window: &mut Window, cx: &mut App) {
    let restore = window.focused(cx);
    let handle = state.read(cx).handle.clone();
    window.focus(&handle);
    state.update(cx, |state, cx| {
        state.restore = restore;
        state.open = true;
        cx.notify();
    });
}

/// Gives the focus back to the element that had it before the list opened, and closes it.
pub(super) fn close(state: &Entity<PopupState>, window: &mut Window, cx: &mut App) {
    let restore = state.update(cx, |state, _| state.restore.take());
    if let Some(restore) = restore {
        window.focus(&restore);
    }
    state.update(cx, |state, cx| {
        state.open = false;
        cx.notify();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_opens_on_trigger_and_closes_on_choice_escape_and_outside_click() {
        assert!(next_open(false, PopupEvent::TriggerClicked));
        assert!(!next_open(true, PopupEvent::TriggerClicked));
        for event in [
            PopupEvent::OptionChosen,
            PopupEvent::Escape,
            PopupEvent::ClickedOutside,
        ] {
            assert!(!next_open(true, event), "{event:?}");
            assert!(!next_open(false, event), "{event:?}");
        }
    }
}
