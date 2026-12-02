//! The filter and selection mechanism of a [`Command`](super::Command): the typed query,
//! which items it shows, the selected item and the scroll offset of the list.

use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Entity, Pixels, ScrollHandle, SharedString, Subscription, Window,
    point, px,
};

use crate::components::{
    input::{InputEvent, InputState},
    select::placement::reveal,
};

/// What a click on an item does, also run by Enter.
pub(super) type Activation = Rc<dyn Fn(&mut Window, &mut App)>;

/// `p-1` of a group, at its top and at its bottom.
const GROUP_PADDING: Pixels = px(4.);
/// `py-1.5 text-xs` of a group heading.
const HEADING_HEIGHT: Pixels = px(28.);
/// `py-1.5 text-sm` of an item.
const ITEM_HEIGHT: Pixels = px(32.);
/// `h-px` of a separator.
const SEPARATOR_HEIGHT: Pixels = px(1.);
/// `max-h-72` of the list.
pub(super) const MAX_LIST_HEIGHT: Pixels = px(288.);
/// `scroll-py-1` of the list.
const SCROLL_PADDING: Pixels = px(4.);

/// What a query shows: the matching items of each group, the groups with a matching item,
/// the separators and the empty state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Visibility {
    pub(super) items: Vec<Vec<bool>>,
    pub(super) groups: Vec<bool>,
    pub(super) separators: bool,
    pub(super) empty: bool,
}

/// A visible row of the list, as the scroll offset sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListRow {
    Separator,
    Group { heading: bool, items: usize },
}

/// One visible item of the last render, as the keyboard sees it.
pub(super) struct NavItem {
    pub(super) enabled: bool,
    pub(super) on_select: Option<Activation>,
}

/// The visible items of the last render, their tops inside the list, and its heights.
#[derive(Default)]
pub(super) struct Rows {
    pub(super) items: Vec<NavItem>,
    pub(super) tops: Vec<Pixels>,
    pub(super) view_height: Pixels,
    pub(super) content_height: Pixels,
}

impl Rows {
    /// The rows of a list with `items` laid out as `rows`.
    pub(super) fn new(items: Vec<NavItem>, rows: &[ListRow]) -> Self {
        let content_height = list_height(rows);
        Self {
            items,
            tops: item_tops(rows),
            view_height: content_height.min(MAX_LIST_HEIGHT),
            content_height,
        }
    }
}

/// Whether every character of `query` appears in `value` in the same order, ignoring case.
pub(super) fn matches(query: &str, value: &str) -> bool {
    let mut value = value.chars().flat_map(char::to_lowercase);
    query
        .chars()
        .flat_map(char::to_lowercase)
        .all(|wanted| value.any(|found| found == wanted))
}

/// What `query` shows of a list whose groups hold items with the values `groups`.
pub(super) fn filter(query: &str, groups: &[Vec<&str>]) -> Visibility {
    let items: Vec<Vec<bool>> = groups
        .iter()
        .map(|values| values.iter().map(|value| matches(query, value)).collect())
        .collect();
    let groups: Vec<bool> = items.iter().map(|group| group.contains(&true)).collect();
    Visibility {
        empty: !groups.contains(&true),
        separators: query.is_empty(),
        items,
        groups,
    }
}

/// The next (or previous) enabled index after `current`, staying at `current` at the end.
/// Without `current`, the first (or last) enabled index.
pub(super) fn step(enabled: &[bool], current: Option<usize>, forward: bool) -> Option<usize> {
    let next = match (current, forward) {
        (Some(current), true) => (current + 1..enabled.len()).find(|&ix| enabled[ix]),
        (Some(current), false) => (0..current).rev().find(|&ix| enabled[ix]),
        (None, true) => enabled.iter().position(|enabled| *enabled),
        (None, false) => enabled.iter().rposition(|enabled| *enabled),
    };
    next.or(current)
}

/// The top of every visible item inside the list.
pub(super) fn item_tops(rows: &[ListRow]) -> Vec<Pixels> {
    let mut tops = Vec::new();
    let mut y = px(0.);
    for row in rows {
        if let ListRow::Group { heading, items } = *row {
            let first = y + GROUP_PADDING + if heading { HEADING_HEIGHT } else { px(0.) };
            tops.extend((0..items).map(|ix| first + ITEM_HEIGHT * ix as f32));
        }
        y += row_height(*row);
    }
    tops
}

/// The height of the content of the list.
pub(super) fn list_height(rows: &[ListRow]) -> Pixels {
    rows.iter()
        .fold(px(0.), |height, row| height + row_height(*row))
}

fn row_height(row: ListRow) -> Pixels {
    match row {
        ListRow::Separator => SEPARATOR_HEIGHT,
        ListRow::Group { heading, items } => {
            GROUP_PADDING * 2.
                + if heading { HEADING_HEIGHT } else { px(0.) }
                + ITEM_HEIGHT * items as f32
        }
    }
}

/// The scroll offset that shows the item at `top` with 4px of padding above and below it,
/// kept between the top and the end of the content.
fn scroll_to(scroll: Pixels, view_height: Pixels, content_height: Pixels, top: Pixels) -> Pixels {
    reveal(
        scroll,
        view_height,
        top - SCROLL_PADDING,
        ITEM_HEIGHT + SCROLL_PADDING * 2.,
    )
    .min(content_height - view_height)
    .max(px(0.))
}

/// State kept while the command is rendered.
pub(super) struct CommandState {
    pub(super) query: Entity<InputState>,
    /// The index of the selected item among the visible items of the last render.
    pub(super) selected: Option<usize>,
    /// Set when created and after each query change: the next render selects the first item.
    selection_pending: bool,
    /// Set when created inside a dialog: the next render focuses the input.
    focus_pending: bool,
    pub(super) scroll: ScrollHandle,
    rows: Rows,
    _query_changes: Subscription,
}

impl CommandState {
    /// An empty query with the first item to select; `focus` focuses the input on the next
    /// render.
    pub(super) fn new(focus: bool, cx: &mut Context<Self>) -> Self {
        let query = cx.new(InputState::new);
        let query_changes = cx.subscribe(&query, |state, _, _: &InputEvent, cx| {
            state.selection_pending = true;
            state.scroll.set_offset(point(px(0.), px(0.)));
            cx.notify();
        });
        Self {
            query,
            selected: None,
            selection_pending: true,
            focus_pending: focus,
            scroll: ScrollHandle::new(),
            rows: Rows::default(),
            _query_changes: query_changes,
        }
    }

    /// The typed text.
    pub(super) fn query_text(&self, cx: &App) -> SharedString {
        self.query.read(cx).text()
    }

    /// Selects the first enabled visible item when a selection is pending.
    pub(super) fn sync_selection(&mut self, enabled: &[bool]) {
        if self.selection_pending {
            self.selected = step(enabled, None, true);
            self.selection_pending = false;
        }
    }

    /// Whether the input must take the focus now; true only once.
    pub(super) fn take_focus_pending(&mut self) -> bool {
        std::mem::take(&mut self.focus_pending)
    }

    /// Keeps the visible items of this render for the keyboard.
    pub(super) fn set_rows(&mut self, rows: Rows) {
        self.rows = rows;
    }

    /// Selects the item `ix`. Returns whether the selection changed.
    pub(super) fn select(&mut self, ix: usize) -> bool {
        let changed = self.selected != Some(ix);
        self.selected = Some(ix);
        changed
    }

    /// Moves the selection to the next or previous enabled item and scrolls it into view.
    pub(super) fn step(&mut self, forward: bool) {
        let enabled: Vec<bool> = self.rows.items.iter().map(|item| item.enabled).collect();
        self.selected = step(&enabled, self.selected, forward);
        if let Some(top) = self.selected.and_then(|ix| self.rows.tops.get(ix)) {
            let offset = self.scroll.offset();
            let scroll = scroll_to(
                -offset.y,
                self.rows.view_height,
                self.rows.content_height,
                *top,
            );
            self.scroll.set_offset(point(offset.x, -scroll));
        }
    }

    /// What Enter does: the `on_select` of the selected item, when it is enabled.
    pub(super) fn confirm(&self) -> Option<Activation> {
        self.selected
            .and_then(|ix| self.rows.items.get(ix))
            .filter(|item| item.enabled)
            .and_then(|item| item.on_select.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_ignores_case_and_needs_letters_in_order() {
        assert!(matches("cal", "Calendar"));
        assert!(matches("cal", "Calculator"));
        assert!(matches("CLR", "Calculator"));
        assert!(!matches("lac", "Calendar"));
        assert!(matches("", "Calendar"));
        assert!(matches("", ""));
        assert!(!matches("a", ""));
    }

    #[test]
    fn filter_hides_groups_separators_and_shows_empty() {
        let groups = vec![vec!["Calendar", "Search Emoji"], vec!["Profile"]];
        assert_eq!(
            filter("", &groups),
            Visibility {
                items: vec![vec![true, true], vec![true]],
                groups: vec![true, true],
                separators: true,
                empty: false,
            }
        );
        assert_eq!(
            filter("emo", &groups),
            Visibility {
                items: vec![vec![false, true], vec![false]],
                groups: vec![true, false],
                separators: false,
                empty: false,
            }
        );
        assert_eq!(
            filter("zzz", &groups),
            Visibility {
                items: vec![vec![false, false], vec![false]],
                groups: vec![false, false],
                separators: false,
                empty: true,
            }
        );
        assert!(filter("", &[]).empty);
    }

    #[test]
    fn step_skips_disabled_items_and_stops_at_the_ends() {
        let enabled = [true, false, true];
        assert_eq!(step(&enabled, None, true), Some(0));
        assert_eq!(step(&enabled, None, false), Some(2));
        assert_eq!(step(&enabled, Some(0), true), Some(2));
        assert_eq!(step(&enabled, Some(2), true), Some(2));
        assert_eq!(step(&enabled, Some(2), false), Some(0));
        assert_eq!(step(&enabled, Some(0), false), Some(0));
        assert_eq!(step(&[false, false], None, true), None);
        assert_eq!(step(&[], None, false), None);
    }

    #[test]
    fn item_tops_follow_headings_and_separators() {
        let rows = [
            ListRow::Group {
                heading: true,
                items: 2,
            },
            ListRow::Separator,
            ListRow::Group {
                heading: true,
                items: 1,
            },
        ];
        assert_eq!(item_tops(&rows), vec![px(32.), px(64.), px(133.)]);
        assert_eq!(list_height(&rows), px(169.));
        let plain = [ListRow::Group {
            heading: false,
            items: 1,
        }];
        assert_eq!(item_tops(&plain), vec![px(4.)]);
        assert_eq!(list_height(&plain), px(40.));
    }

    #[test]
    fn scroll_to_keeps_4px_around_the_item_and_stays_in_the_content() {
        let (view, content) = (px(288.), px(600.));
        assert_eq!(scroll_to(px(0.), view, content, px(100.)), px(0.));
        assert_eq!(
            scroll_to(px(0.), view, content, px(300.)),
            px(300. + 36. - 288.)
        );
        assert_eq!(scroll_to(px(200.), view, content, px(100.)), px(96.));
        assert_eq!(scroll_to(px(0.), view, content, px(4.)), px(0.));
        assert_eq!(scroll_to(px(0.), view, content, px(564.)), px(600. - 288.));
    }
}
