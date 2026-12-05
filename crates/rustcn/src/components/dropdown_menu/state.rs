//! The state of an open menu ([`DropdownMenu`](super::DropdownMenu),
//! [`ContextMenu`](crate::ContextMenu) or a menu of a [`Menubar`](crate::Menubar)): focus, the
//! highlighted entries, the open submenus, and the bounds the panels are placed against.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui::{App, Bounds, Context, Entity, FocusHandle, Pixels, Point, Window};

/// The bounds of each sub trigger, by the path of its entry.
pub(super) type SubBounds = Rc<RefCell<HashMap<Vec<usize>, Bounds<Pixels>>>>;

/// What a click on an entry does, also run by Enter and Space.
pub(super) type Activation = Rc<dyn Fn(&mut Window, &mut App)>;

/// One navigable entry of an open menu level, as the keyboard sees it.
pub(super) struct NavEntry {
    pub(super) enabled: bool,
    pub(super) activate: Activation,
    /// For a sub trigger: which entries of its submenu are enabled.
    pub(super) submenu: Option<Vec<bool>>,
}

/// The highlighted entries and the open submenus. `path[i]` is the index of the highlighted
/// entry among the navigable entries of menu level `i`; the sub triggers at `path[..open]`
/// have their submenu open. Always `open <= path.len()`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Highlight {
    pub(super) path: Vec<usize>,
    pub(super) open: usize,
}

impl Highlight {
    /// Highlights the entry at `path`. A sub trigger also opens its submenu; any other entry
    /// closes the submenus below its own level.
    pub(super) fn hover(&mut self, path: &[usize], sub_trigger: bool) {
        self.path = path.to_vec();
        self.open = if sub_trigger {
            path.len()
        } else {
            path.len().saturating_sub(1)
        };
    }

    /// Removes the highlight of the entry at `path` when the pointer leaves it, unless it is
    /// a sub trigger whose submenu is open.
    pub(super) fn unhover(&mut self, path: &[usize]) {
        if self.path == path && self.open < self.path.len() {
            self.path.pop();
        }
    }

    /// Moves the highlight of the deepest open level to the next or previous enabled entry,
    /// wrapping around. Without a highlight there, it starts at the first or last one.
    pub(super) fn step(&mut self, enabled: &[bool], forward: bool) {
        let current = self.path.get(self.open).copied();
        if let Some(next) = next_enabled(enabled, current, forward) {
            self.path.truncate(self.open);
            self.path.push(next);
        }
    }

    /// Opens the submenu of the highlighted sub trigger and highlights its first enabled entry.
    pub(super) fn enter_submenu(&mut self, enabled_in_sub: &[bool]) {
        self.open = self.path.len();
        if let Some(first) = enabled_in_sub.iter().position(|enabled| *enabled) {
            self.path.push(first);
        }
    }

    /// Closes the deepest open submenu and leaves the highlight on its sub trigger. Returns
    /// whether a submenu was open.
    pub(super) fn leave_submenu(&mut self) -> bool {
        if self.open == 0 {
            return false;
        }
        self.path.truncate(self.open);
        self.open -= 1;
        true
    }

    /// The index of the highlighted entry of the deepest open level.
    fn current(&self) -> Option<usize> {
        self.path.get(self.open).copied()
    }
}

/// The enabled entry after (or before) `current`, wrapping around.
fn next_enabled(enabled: &[bool], current: Option<usize>, forward: bool) -> Option<usize> {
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

/// State kept while the menu is in the element tree.
pub(crate) struct MenuState {
    pub(super) handle: FocusHandle,
    restore: Option<FocusHandle>,
    was_open: bool,
    pub(super) highlight: Highlight,
    pub(crate) trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Where the menu was last opened with a right click; forgotten when it closes.
    pub(crate) pointer: Option<Point<Pixels>>,
    pub(super) sub_bounds: SubBounds,
    /// The navigable entries of each open level, from the last render.
    pub(super) nav: Vec<Vec<NavEntry>>,
}

impl MenuState {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            handle: cx.focus_handle(),
            restore: None,
            was_open: false,
            highlight: Highlight::default(),
            trigger_bounds: Rc::default(),
            pointer: None,
            sub_bounds: Rc::default(),
            nav: Vec::new(),
        }
    }

    /// Moves the highlight of the deepest open level, see [`Highlight::step`].
    pub(super) fn step(&mut self, forward: bool) {
        let enabled: Vec<bool> = self
            .nav
            .get(self.highlight.open)
            .map(|level| level.iter().map(|entry| entry.enabled).collect())
            .unwrap_or_default();
        self.highlight.step(&enabled, forward);
    }

    /// What Enter does: the activation of the highlighted entry, when it is enabled.
    pub(super) fn confirm(&self) -> Option<Activation> {
        self.highlighted().map(|entry| entry.activate.clone())
    }

    /// Opens the submenu of the highlighted sub trigger. Returns whether a submenu is open
    /// now with the keyboard in it: one just opened, or one the pointer opened, with nothing
    /// highlighted in it yet.
    pub(super) fn open_submenu(&mut self) -> bool {
        let submenu = self.highlighted().and_then(|entry| entry.submenu.clone());
        if let Some(submenu) = submenu {
            self.highlight.enter_submenu(&submenu);
            return true;
        }
        self.highlight.open > 0 && self.highlight.path.len() == self.highlight.open
    }

    /// Whether `position` is on the trigger.
    pub(super) fn on_trigger(&self, position: Point<Pixels>) -> bool {
        self.trigger_bounds
            .get()
            .is_some_and(|bounds| bounds.contains(&position))
    }

    /// Moves the menu to `pointer`, like a new right click, with nothing highlighted and no
    /// submenu open.
    pub(super) fn reopen_at(&mut self, pointer: Point<Pixels>) {
        self.pointer = Some(pointer);
        self.highlight = Highlight::default();
        self.sub_bounds.borrow_mut().clear();
    }

    fn highlighted(&self) -> Option<&NavEntry> {
        let ix = self.highlight.current()?;
        self.nav
            .get(self.highlight.open)?
            .get(ix)
            .filter(|entry| entry.enabled)
    }
}

/// Follows a change of `open`: opening keeps the focused element and focuses the menu,
/// closing focuses the kept element again. Both start without a highlight and forget the
/// trigger bounds, which were measured before the change: a trigger button is still pressed
/// then, 1px lower. The root panel waits for bounds measured while the menu is open.
pub(super) fn sync_open(state: &Entity<MenuState>, open: bool, window: &mut Window, cx: &mut App) {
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
        if !open {
            state.pointer = None;
        }
        state.highlight = Highlight::default();
        state.trigger_bounds.set(None);
        state.sub_bounds.borrow_mut().clear();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn highlight(path: &[usize], open: usize) -> Highlight {
        Highlight {
            path: path.to_vec(),
            open,
        }
    }

    #[test]
    fn hover_opens_submenus_and_unhover_keeps_them() {
        let mut state = Highlight::default();
        state.hover(&[1], true);
        assert_eq!(state, highlight(&[1], 1));
        state.unhover(&[1]);
        assert_eq!(state, highlight(&[1], 1));
        state.hover(&[1, 0], false);
        assert_eq!(state, highlight(&[1, 0], 1));
        state.unhover(&[1, 0]);
        assert_eq!(state, highlight(&[1], 1));
        state.hover(&[1, 2], true);
        assert_eq!(state, highlight(&[1, 2], 2));
        state.hover(&[2], false);
        assert_eq!(state, highlight(&[2], 0));
        state.unhover(&[1]);
        assert_eq!(state, highlight(&[2], 0));
        state.unhover(&[2]);
        assert_eq!(state, highlight(&[], 0));
    }

    #[test]
    fn step_wraps_and_skips_disabled_entries() {
        let enabled = [true, false, true];
        let mut state = Highlight::default();
        state.step(&enabled, true);
        assert_eq!(state, highlight(&[0], 0));
        state.step(&enabled, true);
        assert_eq!(state, highlight(&[2], 0));
        state.step(&enabled, true);
        assert_eq!(state, highlight(&[0], 0));
        state.step(&enabled, false);
        assert_eq!(state, highlight(&[2], 0));

        let mut state = Highlight::default();
        state.step(&enabled, false);
        assert_eq!(state, highlight(&[2], 0));

        let mut state = highlight(&[1], 1);
        state.step(&[false, true], true);
        assert_eq!(state, highlight(&[1, 1], 1));

        let mut state = Highlight::default();
        state.step(&[false, false], true);
        assert_eq!(state, Highlight::default());
    }

    #[test]
    fn arrows_enter_and_leave_submenus() {
        let mut state = highlight(&[1], 0);
        state.enter_submenu(&[false, true]);
        assert_eq!(state, highlight(&[1, 1], 1));
        assert!(state.leave_submenu());
        assert_eq!(state, highlight(&[1], 0));
        assert!(!state.leave_submenu());
        assert_eq!(state, highlight(&[1], 0));
    }
}
