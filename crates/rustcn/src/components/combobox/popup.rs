//! The open and close mechanism of the list of a [`Combobox`](super::Combobox): the open flag,
//! the text field and its query, the focus, the highlighted row and the measured rows.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, Focusable, Pixels, ScrollHandle,
    SharedString, Subscription, Window, point, px,
};

use crate::components::{
    input::{InputEvent, InputState},
    select::{placement::reveal, popup::step},
};

/// What choosing a row does, also run by Enter.
pub(super) type Activation = Rc<dyn Fn(&mut Window, &mut App)>;

/// What happens to the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PopupEvent {
    InputPressed,
    Typed,
    Down,
    TriggerClicked,
    ItemChosen,
    Escape,
    ClickedOutside,
}

/// What the list opens against.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AnchorKind {
    #[default]
    Input,
    Chips,
    Trigger,
}

/// How the combobox of the last render behaves.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mode {
    pub(super) anchor: AnchorKind,
    /// The content has its own search field.
    pub(super) search: bool,
    pub(super) multiple: bool,
    pub(super) auto_highlight: bool,
}

impl Mode {
    /// The text field shows the label of the selected item while the list is closed.
    pub(super) fn label_in_field(self) -> bool {
        self.anchor == AnchorKind::Input && !self.multiple
    }

    /// The list takes the focus itself: there is no text field.
    fn focuses_panel(self) -> bool {
        self.anchor == AnchorKind::Trigger && !self.search
    }
}

/// Whether the list is open after `event`: a press on the field, typing and Down open it, a
/// click on a trigger toggles it, a choice closes it unless `multiple`, and Escape and an
/// outside click close it.
pub(super) fn next_open(open: bool, event: PopupEvent, multiple: bool) -> bool {
    match event {
        PopupEvent::InputPressed | PopupEvent::Typed | PopupEvent::Down => true,
        PopupEvent::TriggerClicked => !open,
        PopupEvent::ItemChosen => open && multiple,
        PopupEvent::Escape | PopupEvent::ClickedOutside => false,
    }
}

/// Whether an item labelled `label` shows for `query`: it contains it, ignoring case.
pub(super) fn matches(label: &str, query: &str) -> bool {
    label.to_lowercase().contains(&query.to_lowercase())
}

/// The value after choosing `item`: only `item` in single mode; `item` added at the end
/// or removed in multiple mode.
pub(super) fn chosen(
    value: &[SharedString],
    item: &SharedString,
    multiple: bool,
) -> Vec<SharedString> {
    if !multiple {
        return vec![item.clone()];
    }
    if value.contains(item) {
        value.iter().filter(|v| *v != item).cloned().collect()
    } else {
        value.iter().cloned().chain([item.clone()]).collect()
    }
}

/// The row highlighted when the list opens or the query changes: the first enabled one with
/// `auto`, none without.
pub(super) fn first_highlight(enabled: &[bool], auto: bool) -> Option<usize> {
    if auto {
        enabled.iter().position(|enabled| *enabled)
    } else {
        None
    }
}

/// State kept while the combobox is in the element tree.
pub(super) struct ComboboxState {
    pub(super) open: bool,
    /// The focus of the list when it has no text field.
    pub(super) handle: FocusHandle,
    restore: Option<FocusHandle>,
    /// The text of the field: the query, or the label of the selected item.
    pub(super) input: Entity<InputState>,
    _typing: Subscription,
    /// The user typed since the list opened: the text is the query.
    typed: bool,
    /// The value whose label the field shows; `None` when the field needs a new text.
    pub(super) shown_value: Option<Vec<SharedString>>,
    /// The index of the highlighted row among the shown items.
    pub(super) highlighted: Option<usize>,
    /// The next render highlights the first row again.
    rehighlight: bool,
    pub(super) scroll: ScrollHandle,
    pub(super) anchor_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// The window bounds of each shown row, after the last prepaint.
    pub(super) row_bounds: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
    /// What choosing each shown row does; `None` for a disabled item.
    pub(super) rows: Vec<Option<Activation>>,
    pub(super) mode: Mode,
}

impl ComboboxState {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let input = cx.new(InputState::new);
        let typing = cx.subscribe(&input, |state, _, _: &InputEvent, cx| state.typed(cx));
        Self {
            open: false,
            handle: cx.focus_handle(),
            restore: None,
            input,
            _typing: typing,
            typed: false,
            shown_value: None,
            highlighted: None,
            rehighlight: false,
            scroll: ScrollHandle::new(),
            anchor_bounds: Rc::default(),
            row_bounds: Rc::default(),
            rows: Vec::new(),
            mode: Mode::default(),
        }
    }

    /// The text the items are filtered with: empty until the user types.
    pub(super) fn query(&self, cx: &App) -> SharedString {
        if self.typed {
            self.input.read(cx).text()
        } else {
            SharedString::default()
        }
    }

    /// Highlights the first row when the list opened or the query changed. `enabled` tells,
    /// for each shown row, whether its item is enabled.
    pub(super) fn settle_highlight(&mut self, enabled: &[bool]) {
        if std::mem::take(&mut self.rehighlight) {
            self.highlighted = first_highlight(enabled, self.mode.auto_highlight);
        }
    }

    /// Opens the list on a typed text.
    fn typed(&mut self, cx: &mut Context<Self>) {
        if !self.open && next_open(self.open, PopupEvent::Typed, self.mode.multiple) {
            self.show();
        }
        self.typed = true;
        self.rehighlight = true;
        cx.notify();
    }

    /// Marks the list open on an empty query, scrolled to its top.
    fn show(&mut self) {
        self.open = true;
        self.typed = false;
        self.highlighted = None;
        self.rehighlight = true;
        self.scroll.set_offset(point(px(0.), px(0.)));
    }

    /// Moves the highlight to the next or previous enabled row and scrolls it into view.
    pub(super) fn step(&mut self, forward: bool) {
        let enabled: Vec<bool> = self.rows.iter().map(Option::is_some).collect();
        self.highlighted = step(&enabled, self.highlighted, forward);
        self.reveal_highlighted();
    }

    fn reveal_highlighted(&self) {
        let row = self
            .highlighted
            .and_then(|ix| self.row_bounds.borrow().get(ix).copied().flatten());
        let Some(row) = row else {
            return;
        };
        let view = self.scroll.bounds();
        let offset = self.scroll.offset();
        let scroll = -offset.y;
        let top = row.top() - view.top() + scroll;
        let next = reveal(scroll, view.size.height, top, row.size.height);
        self.scroll.set_offset(point(offset.x, -next));
    }

    /// Highlights the row `ix` while the pointer is over it, and removes the highlight when
    /// the pointer leaves it.
    pub(super) fn hover(&mut self, ix: usize, hovered: bool) {
        if hovered {
            self.highlighted = Some(ix);
        } else if self.highlighted == Some(ix) {
            self.highlighted = None;
        }
    }

    /// What choosing the highlighted row does, when its item is enabled.
    pub(super) fn confirm(&self) -> Option<Activation> {
        self.highlighted
            .and_then(|ix| self.rows.get(ix).cloned().flatten())
    }

    /// Empties the query of a list that stays open after a choice.
    fn reset_query(&mut self) {
        self.typed = false;
        self.rehighlight = true;
    }
}

/// Opens or closes the list after `event`.
pub(super) fn send(
    state: &Entity<ComboboxState>,
    event: PopupEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let (current, multiple) = {
        let state = state.read(cx);
        (state.open, state.mode.multiple)
    };
    match (current, next_open(current, event, multiple)) {
        (false, true) => open(state, window, cx),
        (true, false) => close(state, window, cx),
        _ => {}
    }
}

/// Runs after a choice: closes the list in single mode, empties the query of a list that
/// stays open, and keeps the focus in a field outside the list.
pub(super) fn chose(state: &Entity<ComboboxState>, window: &mut Window, cx: &mut App) {
    send(state, PopupEvent::ItemChosen, window, cx);
    let (open, mode, input) = {
        let state = state.read(cx);
        (state.open, state.mode, state.input.clone())
    };
    if open {
        state.update(cx, |state, cx| {
            state.reset_query();
            cx.notify();
        });
        clear_text(&input, cx);
    }
    if mode.anchor != AnchorKind::Trigger {
        window.focus(&input.read(cx).focus_handle(cx));
    }
}

/// Focuses the field (or the list without a field), and opens the list on an empty query.
/// A trigger remembers the focused element and empties the search field.
fn open(state: &Entity<ComboboxState>, window: &mut Window, cx: &mut App) {
    let restore = window.focused(cx);
    let (mode, input, handle) = {
        let state = state.read(cx);
        (state.mode, state.input.clone(), state.handle.clone())
    };
    let target = if mode.focuses_panel() {
        handle
    } else {
        input.read(cx).focus_handle(cx)
    };
    window.focus(&target);
    if mode.anchor == AnchorKind::Trigger {
        clear_text(&input, cx);
    }
    state.update(cx, |state, cx| {
        state.restore = restore.filter(|_| mode.anchor == AnchorKind::Trigger);
        state.show();
        cx.notify();
    });
}

/// Closes the list. A trigger gets the focus back. The field gets the label of the selected
/// item again, or loses its query.
fn close(state: &Entity<ComboboxState>, window: &mut Window, cx: &mut App) {
    let restore = state.update(cx, |state, _| state.restore.take());
    if let Some(restore) = restore {
        window.focus(&restore);
    }
    let (mode, input) = {
        let state = state.read(cx);
        (state.mode, state.input.clone())
    };
    if !mode.label_in_field() {
        clear_text(&input, cx);
    }
    state.update(cx, |state, cx| {
        state.open = false;
        state.typed = false;
        state.highlighted = None;
        state.rows.clear();
        state.shown_value = None;
        cx.notify();
    });
}

fn clear_text(input: &Entity<InputState>, cx: &mut App) {
    input.update(cx, |input, cx| input.set_text("", cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_opens_on_press_typing_down_and_trigger_and_closes_on_escape_outside_click_and_single_choice()
     {
        for open in [false, true] {
            for multiple in [false, true] {
                for event in [
                    PopupEvent::InputPressed,
                    PopupEvent::Typed,
                    PopupEvent::Down,
                ] {
                    assert!(next_open(open, event, multiple), "{event:?}");
                }
                for event in [PopupEvent::Escape, PopupEvent::ClickedOutside] {
                    assert!(!next_open(open, event, multiple), "{event:?}");
                }
                assert_eq!(next_open(open, PopupEvent::TriggerClicked, multiple), !open);
            }
        }
        assert!(!next_open(true, PopupEvent::ItemChosen, false));
        assert!(next_open(true, PopupEvent::ItemChosen, true));
        assert!(!next_open(false, PopupEvent::ItemChosen, true));
    }

    #[test]
    fn matches_ignores_case() {
        assert!(matches("Next.js", "next"));
        assert!(matches("Next.js", "XT.J"));
        assert!(matches("Next.js", ""));
        assert!(!matches("Next.js", "svelte"));
    }

    #[test]
    fn chosen_replaces_in_single_mode_and_toggles_in_multiple_mode() {
        let value: Vec<SharedString> = vec!["a".into(), "b".into()];
        assert_eq!(
            chosen(&value, &"c".into(), false),
            vec![SharedString::from("c")]
        );
        assert_eq!(
            chosen(&value, &"a".into(), false),
            vec![SharedString::from("a")]
        );
        assert_eq!(
            chosen(&value, &"c".into(), true),
            vec![
                SharedString::from("a"),
                SharedString::from("b"),
                SharedString::from("c")
            ]
        );
        assert_eq!(
            chosen(&value, &"a".into(), true),
            vec![SharedString::from("b")]
        );
    }

    #[test]
    fn first_highlight_needs_auto_highlight() {
        assert_eq!(first_highlight(&[false, true, true], true), Some(1));
        assert_eq!(first_highlight(&[false, true, true], false), None);
        assert_eq!(first_highlight(&[false], true), None);
        assert_eq!(first_highlight(&[], true), None);
    }

    #[test]
    fn mode_tells_where_the_focus_and_the_label_go() {
        let input = Mode::default();
        assert!(input.label_in_field());
        assert!(!input.focuses_panel());
        let multiple = Mode {
            multiple: true,
            ..Mode::default()
        };
        assert!(!multiple.label_in_field());
        let trigger = Mode {
            anchor: AnchorKind::Trigger,
            ..Mode::default()
        };
        assert!(trigger.focuses_panel());
        assert!(!trigger.label_in_field());
        let search = Mode {
            search: true,
            ..trigger
        };
        assert!(!search.focuses_panel());
    }
}
