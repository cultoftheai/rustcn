//! Keyboard focus of the controls: their key context and keys, the focus ring shown while the
//! keyboard drives the focus (CSS `:focus-visible`), and the roving focus of a group of items.

use std::rc::Rc;

use gpui::{
    Action, App, Div, ElementId, FocusHandle, Global, InteractiveElement, KeyBinding, MouseButton,
    Pixels, Stateful, Window, prelude::*,
};

use crate::{components::native_select::invalid_ring, theme::Theme};

gpui::actions!(
    control,
    [
        Space,
        Enter,
        Up,
        Down,
        Left,
        Right,
        Home,
        End,
        PageUp,
        PageDown,
        FocusNext,
        FocusPrevious
    ]
);

const KEY_CONTEXT: &str = "Control";

/// Whether the last input of the user was a keystroke rather than a mouse press.
#[derive(Default)]
struct KeyboardModality(bool);

impl Global for KeyboardModality {}

type MoveHandler = dyn Fn(Move, &mut Window, &mut App);

/// A move of the focus among the items of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    Previous,
    Next,
    First,
    Last,
}

/// The arrow keys that move the focus in a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arrows {
    Horizontal,
    Vertical,
    Both,
}

/// The items of a group that the arrow, Home and End keys move the focus between.
pub(crate) struct Roving {
    pub(crate) handles: Vec<FocusHandle>,
    pub(crate) enabled: Vec<bool>,
    pub(crate) arrows: Arrows,
}

/// Binds the keys of a focused control and tracks whether the keyboard drives the focus.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("space", Space, context),
        KeyBinding::new("enter", Enter, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("pageup", PageUp, context),
        KeyBinding::new("pagedown", PageDown, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
    ]);
    cx.intercept_keystrokes(|_, window, cx| set_keyboard(true, window, cx))
        .detach();
}

fn set_keyboard(keyboard: bool, window: &mut Window, cx: &mut App) {
    if cx.default_global::<KeyboardModality>().0 != keyboard {
        cx.set_global(KeyboardModality(keyboard));
        window.refresh();
    }
}

/// The focus handle of the control `id`, kept in its element state. It is a tab stop.
pub(crate) fn focus_handle(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
        .tab_stop(true)
}

/// The focus handles of the `count` items of the group `id`, kept in its element state.
pub(crate) fn item_handles(
    id: &ElementId,
    count: usize,
    window: &mut Window,
    cx: &mut App,
) -> Vec<FocusHandle> {
    let handles = window.use_keyed_state(id.clone(), cx, |_, _| Vec::<FocusHandle>::new());
    handles.update(cx, |handles, cx| {
        let len = handles.len().max(count);
        handles.resize_with(len, || cx.focus_handle());
        handles[..count].to_vec()
    })
}

/// Makes `element` the focus target of `handle` in the control key context: Tab and Shift-Tab
/// move the focus on, and a mouse press hides the focus ring.
pub(crate) fn focusable<E: InteractiveElement>(element: E, handle: &FocusHandle) -> E {
    element
        .key_context(KEY_CONTEXT)
        .track_focus(handle)
        .on_action(|_: &FocusNext, window, _| window.focus_next())
        .on_action(|_: &FocusPrevious, window, _| window.focus_prev())
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            set_keyboard(false, window, cx)
        })
}

/// Focuses `handle` after a mouse press elsewhere than on its element, without the ring.
pub(crate) fn focus_by_pointer(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    set_keyboard(false, window, cx);
    window.focus(handle);
}

/// Calls `press` on a click and on Space, and also on Enter when `enter`.
pub(crate) fn on_press(
    element: Stateful<Div>,
    enter: bool,
    press: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let press = Rc::new(press);
    let (space, key) = (press.clone(), press.clone());
    element
        .on_click(move |_, window, cx| press(window, cx))
        .on_action(move |_: &Space, window, cx| space(window, cx))
        .when(enter, |element| {
            element.on_action(move |_: &Enter, window, cx| key(window, cx))
        })
}

/// Whether `handle` shows its focus ring: it is focused and the last input was a keystroke.
pub(crate) fn shows_ring(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    handle.is_focused(window) && cx.try_global::<KeyboardModality>().is_some_and(|k| k.0)
}

/// The `ring-3 ring-ring/50` around a focused control with corners of `radius`.
pub(crate) fn focus_ring(radius: Pixels, theme: &Theme) -> Div {
    invalid_ring(theme.ring.opacity(0.5), radius)
}

/// The item that Tab reaches in a group: the selected one when enabled, else the first enabled
/// one.
pub(crate) fn tab_stop(enabled: &[bool], selected: Option<usize>) -> Option<usize> {
    selected
        .filter(|&ix| enabled[ix])
        .or_else(|| enabled.iter().position(|&enabled| enabled))
}

/// The item the focus moves to from `from`, skipping disabled items. Previous and Next wrap.
fn target(enabled: &[bool], from: usize, movement: Move) -> Option<usize> {
    let count = enabled.len();
    let candidates: Vec<usize> = match movement {
        Move::First => (0..count).collect(),
        Move::Last => (0..count).rev().collect(),
        Move::Next => (1..=count).map(|offset| (from + offset) % count).collect(),
        Move::Previous => (1..=count)
            .map(|offset| (from + count - offset) % count)
            .collect(),
    };
    candidates.into_iter().find(|&ix| enabled[ix])
}

impl Roving {
    /// Adds the keys to the root of the group. After each move, `on_move` gets the index of the
    /// newly focused item.
    pub(crate) fn keys<E: InteractiveElement + FluentBuilder>(
        self,
        root: E,
        on_move: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> E {
        let arrows = self.arrows;
        let go: Rc<MoveHandler> = Rc::new(move |movement, window, cx| {
            if let Some(ix) = self.target(movement, window) {
                window.focus(&self.handles[ix]);
                on_move(ix, window, cx);
            }
        });
        let root = bind::<_, Home>(root, &go, Move::First);
        bind::<_, End>(root, &go, Move::Last)
            .when(arrows != Arrows::Vertical, |root| {
                let root = bind::<_, Left>(root, &go, Move::Previous);
                bind::<_, Right>(root, &go, Move::Next)
            })
            .when(arrows != Arrows::Horizontal, |root| {
                let root = bind::<_, Up>(root, &go, Move::Previous);
                bind::<_, Down>(root, &go, Move::Next)
            })
    }

    fn target(&self, movement: Move, window: &Window) -> Option<usize> {
        let from = self
            .handles
            .iter()
            .position(|handle| handle.is_focused(window))?;
        target(&self.enabled, from, movement)
    }
}

fn bind<E: InteractiveElement, A: Action>(root: E, go: &Rc<MoveHandler>, movement: Move) -> E {
    let go = go.clone();
    root.on_action(move |_: &A, window, cx| go(movement, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_and_previous_skip_disabled_items_and_wrap() {
        let enabled = [true, false, true, true];
        assert_eq!(target(&enabled, 0, Move::Next), Some(2));
        assert_eq!(target(&enabled, 3, Move::Next), Some(0));
        assert_eq!(target(&enabled, 2, Move::Previous), Some(0));
        assert_eq!(target(&enabled, 0, Move::Previous), Some(3));
    }

    #[test]
    fn first_and_last_are_the_ends_among_enabled_items() {
        let enabled = [false, true, true, false];
        assert_eq!(target(&enabled, 2, Move::First), Some(1));
        assert_eq!(target(&enabled, 1, Move::Last), Some(2));
    }

    #[test]
    fn without_enabled_items_the_focus_stays() {
        assert_eq!(target(&[false, false], 0, Move::Next), None);
        assert_eq!(target(&[], 0, Move::First), None);
    }

    #[test]
    fn tab_stop_is_the_selected_enabled_item_or_the_first_enabled() {
        let enabled = [false, true, true];
        assert_eq!(tab_stop(&enabled, Some(2)), Some(2));
        assert_eq!(tab_stop(&enabled, Some(0)), Some(1));
        assert_eq!(tab_stop(&enabled, None), Some(1));
        assert_eq!(tab_stop(&[false], None), None);
    }
}
