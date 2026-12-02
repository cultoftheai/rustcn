//! The open and close mechanism of the list of a [`Select`](super::Select): the open flag,
//! the focus the list takes while it is open, the highlighted item and the scroll offset.

use std::{cell::Cell, rc::Rc};

use gpui::{App, Bounds, Context, Entity, FocusHandle, Pixels, ScrollHandle, Window, point};

use super::placement::reveal;

/// What a click on an item does, also run by Enter and Space.
pub(super) type Activation = Rc<dyn Fn(&mut Window, &mut App)>;

/// What happens to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PopupEvent {
    TriggerClicked,
    ItemChosen,
    Escape,
    ClickedOutside,
}

/// Whether the list is open after `event`: a click on the trigger toggles it, everything else
/// closes it.
fn next_open(open: bool, event: PopupEvent) -> bool {
    match event {
        PopupEvent::TriggerClicked => !open,
        PopupEvent::ItemChosen | PopupEvent::Escape | PopupEvent::ClickedOutside => false,
    }
}

/// The enabled item after (or before) `current`, wrapping around. Without `current`, the
/// first (or last) enabled item.
pub(crate) fn step(enabled: &[bool], current: Option<usize>, forward: bool) -> Option<usize> {
    let len = enabled.len();
    (1..=len)
        .map(|offset| match (current, forward) {
            (Some(current), true) => (current + offset) % len,
            (Some(current), false) => (current + len - offset) % len,
            (None, true) => offset - 1,
            (None, false) => len - offset,
        })
        .find(|&ix| enabled[ix])
}

/// The rows of the open list, as the keyboard sees them, from the last render.
#[derive(Default)]
pub(super) struct Rows {
    /// What choosing each item does; `None` for a disabled item.
    pub(super) items: Vec<Option<Activation>>,
    /// The top of each item inside the list.
    pub(super) tops: Vec<Pixels>,
    /// The height of the visible part of the list.
    pub(super) view_height: Pixels,
}

/// State kept while the select is in the element tree.
pub(super) struct PopupState {
    pub(super) open: bool,
    pub(super) handle: FocusHandle,
    restore: Option<FocusHandle>,
    /// The index of the highlighted item among all items.
    pub(super) highlighted: Option<usize>,
    /// The item highlighted when the list opens: the selected item, when it is enabled.
    pub(super) initial_highlight: Option<usize>,
    /// Set when the list opens: the next render scrolls the list to its first offset.
    pub(super) scroll_pending: bool,
    pub(super) scroll: ScrollHandle,
    pub(super) trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) rows: Rows,
}

impl PopupState {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            handle: cx.focus_handle(),
            restore: None,
            highlighted: None,
            initial_highlight: None,
            scroll_pending: false,
            scroll: ScrollHandle::new(),
            trigger_bounds: Rc::default(),
            rows: Rows::default(),
        }
    }

    /// Moves the highlight to the next or previous enabled item and scrolls it into view.
    pub(super) fn step(&mut self, forward: bool) {
        let enabled: Vec<bool> = self.rows.items.iter().map(Option::is_some).collect();
        self.highlighted = step(&enabled, self.highlighted, forward);
        if let Some(top) = self.highlighted.and_then(|ix| self.rows.tops.get(ix)) {
            let offset = self.scroll.offset();
            let scroll = reveal(-offset.y, self.rows.view_height, *top, super::ITEM_HEIGHT);
            self.scroll.set_offset(point(offset.x, -scroll));
        }
    }

    /// Highlights the item `ix` while the pointer is over it, and removes the highlight when
    /// the pointer leaves it.
    pub(super) fn hover(&mut self, ix: usize, hovered: bool) {
        if hovered {
            self.highlighted = Some(ix);
        } else if self.highlighted == Some(ix) {
            self.highlighted = None;
        }
    }

    /// What choosing the highlighted item does, when it is enabled.
    pub(super) fn confirm(&self) -> Option<Activation> {
        self.highlighted
            .and_then(|ix| self.rows.items.get(ix).cloned().flatten())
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

/// Remembers the focused element, focuses the list and opens it on its initial highlight.
fn open(state: &Entity<PopupState>, window: &mut Window, cx: &mut App) {
    let restore = window.focused(cx);
    let handle = state.read(cx).handle.clone();
    window.focus(&handle);
    state.update(cx, |state, cx| {
        state.restore = restore;
        state.open = true;
        state.highlighted = state.initial_highlight;
        state.scroll_pending = true;
        cx.notify();
    });
}

/// Gives the focus back to the element that had it before the list opened, and closes it.
fn close(state: &Entity<PopupState>, window: &mut Window, cx: &mut App) {
    let restore = state.update(cx, |state, _| state.restore.take());
    if let Some(restore) = restore {
        window.focus(&restore);
    }
    state.update(cx, |state, cx| {
        state.open = false;
        state.highlighted = None;
        state.rows = Rows::default();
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
            PopupEvent::ItemChosen,
            PopupEvent::Escape,
            PopupEvent::ClickedOutside,
        ] {
            assert!(!next_open(true, event), "{event:?}");
            assert!(!next_open(false, event), "{event:?}");
        }
    }

    #[test]
    fn step_wraps_and_skips_disabled_items() {
        let enabled = [true, false, true, true];
        assert_eq!(step(&enabled, None, true), Some(0));
        assert_eq!(step(&enabled, None, false), Some(3));
        assert_eq!(step(&enabled, Some(0), true), Some(2));
        assert_eq!(step(&enabled, Some(2), false), Some(0));
        assert_eq!(step(&enabled, Some(3), true), Some(0));
        assert_eq!(step(&enabled, Some(0), false), Some(3));
        assert_eq!(step(&[false, false], None, true), None);
        assert_eq!(step(&[], None, true), None);
    }
}
