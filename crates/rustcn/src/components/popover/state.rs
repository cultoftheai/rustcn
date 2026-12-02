//! The state of a [`Popover`](super::Popover): focus, and the bounds the panel is placed
//! against.

use std::{cell::Cell, rc::Rc};

use gpui::{App, Bounds, Context, Entity, FocusHandle, Pixels, Size, Window};

/// State kept while the popover is in the element tree.
pub(super) struct PopoverState {
    pub(super) handle: FocusHandle,
    restore: Option<FocusHandle>,
    was_open: bool,
    pub(super) trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) content_size: Rc<Cell<Option<Size<Pixels>>>>,
}

impl PopoverState {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            handle: cx.focus_handle(),
            restore: None,
            was_open: false,
            trigger_bounds: Rc::default(),
            content_size: Rc::default(),
        }
    }
}

/// Follows a change of `open`: opening keeps the focused element and focuses the panel,
/// closing focuses the kept element again. Both forget the trigger bounds and the content
/// size, so the panel waits for bounds measured while it is open.
pub(super) fn sync_open(
    state: &Entity<PopoverState>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if state.read(cx).was_open == open {
        return;
    }
    let restore = if open {
        let restore = window.focused(cx);
        let handle = state.read(cx).handle.clone();
        window.focus(&handle);
        restore
    } else {
        if let Some(restore) = state.update(cx, |state, _| state.restore.take()) {
            window.focus(&restore);
        }
        None
    };
    state.update(cx, |state, _| {
        state.restore = restore;
        state.was_open = open;
        state.trigger_bounds.set(None);
        state.content_size.set(None);
    });
}
