//! shadcn `<Command>`: a menu of commands with a search input that filters them.

mod state;

use std::{panic::Location, rc::Rc};

use gpui::{
    AlignSelf, AnyElement, App, Div, ElementId, Entity, Focusable, FontWeight, Hsla, KeyBinding,
    Pixels, SharedString, Stateful, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    components::{
        dialog::Dialog,
        input_group::{InputGroup, InputGroupAddon, InputGroupInput},
    },
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme},
};
use state::{Activation, CommandState, ListRow, NavItem, Rows, Visibility, filter};

gpui::actions!(command, [SelectNext, SelectPrevious, Confirm]);

const KEY_CONTEXT: &str = "Command";

/// Binds down, up and enter in the key context "Command": they reach a [`Command`] from its
/// focused input.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("enter", Confirm, context),
    ]);
}

/// A search input and a list of commands. Typing filters the items; Down, Up and Enter select
/// and run them while the input has focus. Its id defaults to the call site of
/// [`Command::new`] and keys the typed text and the selection.
#[derive(IntoElement)]
pub struct Command {
    id: ElementId,
    in_dialog: bool,
    style: StyleRefinement,
    children: Vec<CommandChild>,
}

/// What a [`Command`] holds: a [`CommandInput`] or a [`CommandList`].
pub struct CommandChild(Child);

enum Child {
    Input(CommandInput),
    List(CommandList),
}

/// The search input of a [`Command`], with a search icon before it.
#[derive(Default)]
pub struct CommandInput {
    placeholder: SharedString,
}

/// The list of a [`Command`]: up to 288px high, then it scrolls.
#[derive(Default)]
pub struct CommandList {
    entries: Vec<CommandEntry>,
}

/// What a [`CommandList`] holds: a [`CommandEmpty`], a [`CommandGroup`] or a
/// [`CommandSeparator`].
pub struct CommandEntry(Entry);

enum Entry {
    Empty(CommandEmpty),
    Group(CommandGroup),
    Separator(CommandSeparator),
}

/// What a [`CommandList`] shows when no item matches the query.
#[derive(Default)]
pub struct CommandEmpty {
    children: Vec<AnyElement>,
}

/// Items under a muted heading. It is hidden when none of its items matches the query.
#[derive(Default)]
pub struct CommandGroup {
    heading: Option<SharedString>,
    items: Vec<CommandItem>,
}

/// A 1px line between groups, shown only while the query is empty.
#[derive(Default)]
pub struct CommandSeparator;

/// A command. A click or Enter on it calls `on_select`. Its texts are what the query filters.
pub struct CommandItem {
    id: ElementId,
    disabled: bool,
    shortcut: Option<SharedString>,
    on_select: Option<Activation>,
    children: Vec<CommandItemChild>,
}

/// What a [`CommandItem`] holds: a text, which is also its filter value, or an icon.
pub struct CommandItemChild(ItemChild);

enum ItemChild {
    Text(SharedString),
    Icon(Box<Icon>),
}

/// A [`Command`] in a modal dialog at a third of the window height. It is controlled: keep
/// `open` in your view and set it to false in `on_close`. Escape and a click on the backdrop
/// call `on_close`. Each opening starts with an empty query and the input focused.
#[derive(IntoElement)]
pub struct CommandDialog {
    id: ElementId,
    open: bool,
    on_close: Option<Activation>,
    command: Option<Command>,
}

impl_styled!(Command);
impl_parent_element!(CommandEmpty);

impl From<CommandInput> for CommandChild {
    fn from(input: CommandInput) -> Self {
        Self(Child::Input(input))
    }
}

impl From<CommandList> for CommandChild {
    fn from(list: CommandList) -> Self {
        Self(Child::List(list))
    }
}

impl From<CommandEmpty> for CommandEntry {
    fn from(empty: CommandEmpty) -> Self {
        Self(Entry::Empty(empty))
    }
}

impl From<CommandGroup> for CommandEntry {
    fn from(group: CommandGroup) -> Self {
        Self(Entry::Group(group))
    }
}

impl From<CommandSeparator> for CommandEntry {
    fn from(separator: CommandSeparator) -> Self {
        Self(Entry::Separator(separator))
    }
}

impl From<&'static str> for CommandItemChild {
    fn from(text: &'static str) -> Self {
        Self(ItemChild::Text(text.into()))
    }
}

impl From<SharedString> for CommandItemChild {
    fn from(text: SharedString) -> Self {
        Self(ItemChild::Text(text))
    }
}

impl From<String> for CommandItemChild {
    fn from(text: String) -> Self {
        Self(ItemChild::Text(text.into()))
    }
}

impl From<Icon> for CommandItemChild {
    fn from(icon: Icon) -> Self {
        Self(ItemChild::Icon(Box::new(icon)))
    }
}

/// Implements a `#[track_caller]` `Default` that calls `new`.
macro_rules! track_caller_default {
    ($($part:ty),* $(,)?) => {$(
        impl Default for $part {
            #[track_caller]
            fn default() -> Self {
                Self::new()
            }
        }
    )*};
}

track_caller_default!(Command, CommandItem, CommandDialog);

impl Command {
    /// Creates an empty command identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            in_dialog: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the typed text and the selection.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Adds the input or a list.
    pub fn child(mut self, child: impl Into<CommandChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds inputs or lists.
    pub fn children(mut self, children: impl IntoIterator<Item = impl Into<CommandChild>>) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl CommandInput {
    /// Creates an input without placeholder.
    pub fn new() -> Self {
        Self::default()
    }

    /// The text shown in the muted color while the query is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl CommandList {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an entry.
    pub fn child(mut self, entry: impl Into<CommandEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds entries.
    pub fn children(mut self, entries: impl IntoIterator<Item = impl Into<CommandEntry>>) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl CommandEmpty {
    /// Creates an empty state without content.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CommandGroup {
    /// Creates a group without heading and items.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the muted heading above the items.
    pub fn heading(mut self, heading: impl Into<SharedString>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl CommandSeparator {
    /// Creates a separator.
    pub fn new() -> Self {
        Self
    }
}

impl CommandItem {
    /// Creates an empty item identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            disabled: false,
            shortcut: None,
            on_select: None,
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Disables the item: dimmed, never selected, no click or keyboard handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a keyboard hint at the right end of the item.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Sets the handler called by a click or Enter.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Adds a text or an icon.
    pub fn child(mut self, child: impl Into<CommandItemChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds texts or icons.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<CommandItemChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }

    /// The filter value: the texts of the item, joined with a space.
    fn value(&self) -> String {
        self.children
            .iter()
            .filter_map(|CommandItemChild(child)| match child {
                ItemChild::Text(text) => Some(text.as_ref()),
                ItemChild::Icon(_) => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl CommandDialog {
    /// Creates a closed dialog identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            on_close: None,
            command: None,
        }
    }

    /// Overrides the element id, which keys the dialog state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the dialog.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called by Escape and a click on the backdrop. Set `open` to false in
    /// it.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Sets the command. A dialog has one command: a second call replaces the first.
    pub fn child(mut self, command: Command) -> Self {
        self.command = Some(command);
        self
    }
}

impl RenderOnce for Command {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let in_dialog = self.in_dialog;
        let state = window.use_keyed_state(self.id.clone(), cx, move |_, cx| {
            CommandState::new(in_dialog, cx)
        });
        focus_pending_input(&state, window, cx);
        let parts = Parts {
            id: self.id.clone(),
            state: state.clone(),
            in_dialog,
            theme: cx.theme().clone(),
        };
        let mut root = keyboard(parts.root(), &state);
        root.style().refine(&self.style);
        let children: Vec<AnyElement> = self
            .children
            .into_iter()
            .map(|CommandChild(child)| match child {
                Child::Input(input) => parts.input(input, window, cx),
                Child::List(list) => parts.list(list, cx),
            })
            .collect();
        root.children(children)
    }
}

impl RenderOnce for CommandDialog {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let top = dialog_top(window.viewport_size().height);
        let mut dialog = Dialog::new()
            .id(self.id)
            .open(self.open)
            .show_close_button(false)
            .p_0()
            .gap_0()
            .overflow_hidden()
            .mt(top);
        dialog.style().align_self = Some(AlignSelf::FlexStart);
        if let Some(handler) = self.on_close {
            dialog = dialog.on_close(move |window, cx| handler(window, cx));
        }
        dialog.children(self.command.map(|mut command| {
            command.in_dialog = true;
            command
        }))
    }
}

/// Focuses the input of a command that was just created inside a dialog.
fn focus_pending_input(state: &Entity<CommandState>, window: &mut Window, cx: &mut App) {
    if state.update(cx, |state, _| state.take_focus_pending()) {
        let handle = state.read(cx).query.read(cx).focus_handle(cx);
        window.focus(&handle);
    }
}

/// The key context and the Down, Up and Enter actions of the root.
fn keyboard(root: Stateful<Div>, state: &Entity<CommandState>) -> Stateful<Div> {
    let (next, previous, confirm) = (state.clone(), state.clone(), state.clone());
    root.key_context(KEY_CONTEXT)
        .on_action(move |_: &SelectNext, _, cx| step(&next, true, cx))
        .on_action(move |_: &SelectPrevious, _, cx| step(&previous, false, cx))
        .on_action(move |_: &Confirm, window, cx| {
            if let Some(on_select) = confirm.read(cx).confirm() {
                on_select(window, cx);
            }
        })
}

fn step(state: &Entity<CommandState>, forward: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.step(forward);
        cx.notify();
    })
}

/// What the parts of a command share while they render.
struct Parts {
    id: ElementId,
    state: Entity<CommandState>,
    in_dialog: bool,
    theme: Theme,
}

impl Parts {
    /// The rounded popover panel with 4px padding that stacks the input and the list. It is
    /// as high as its content, like `size-full` in a parent of auto height.
    fn root(&self) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .w_full()
            .overflow_hidden()
            .bg(self.theme.popover)
            .text_color(self.theme.popover_foreground)
            .rounded(self.theme.radius_xl)
            .p_1()
    }

    /// The 32px search row: an `InputGroup` with the query and a search icon.
    fn input(&self, input: CommandInput, window: &Window, cx: &App) -> AnyElement {
        let theme = &self.theme;
        let query = self.state.read(cx).query.clone();
        let focused = query.read(cx).focus_handle(cx).is_focused(window);
        let icon = Icon::new(IconName::Search)
            .size_4()
            .flex_shrink_0()
            .opacity(0.5);
        div()
            .px_1()
            .pt_1()
            .child(
                InputGroup::new()
                    .bg(theme.input.opacity(0.3))
                    .border_color(input_border(focused, theme))
                    .child(
                        InputGroupInput::new()
                            .state(&query)
                            .placeholder(input.placeholder),
                    )
                    .child(InputGroupAddon::new().child(icon)),
            )
            .into_any_element()
    }

    /// The visible entries of the list for the current query, scrolled by the state.
    fn list(&self, list: CommandList, cx: &mut App) -> AnyElement {
        let query = self.state.read(cx).query_text(cx);
        let visibility = visibility(&query, &list.entries);
        let enabled = enabled_items(&list.entries, &visibility);
        self.state
            .update(cx, |state, _| state.sync_selection(&enabled));
        let selected = self.state.read(cx).selected;
        let mut walk = ListWalk {
            parts: self,
            visibility: &visibility,
            selected,
            group: 0,
            items: Vec::new(),
            rows: Vec::new(),
        };
        let entries: Vec<AnyElement> = list
            .entries
            .into_iter()
            .filter_map(|CommandEntry(entry)| walk.entry(entry))
            .collect();
        let rows = Rows::new(walk.items, &walk.rows);
        let scroll = self.state.read(cx).scroll.clone();
        self.state.update(cx, |state, _| state.set_rows(rows));
        div()
            .id(ElementId::NamedChild(
                Box::new(self.id.clone()),
                "list".into(),
            ))
            .flex()
            .flex_col()
            .max_h(state::MAX_LIST_HEIGHT)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(entries)
            .into_any_element()
    }
}

/// What the query shows of the groups of `entries`.
fn visibility(query: &str, entries: &[CommandEntry]) -> Visibility {
    let values: Vec<Vec<String>> = groups(entries)
        .map(|group| group.items.iter().map(CommandItem::value).collect())
        .collect();
    let values: Vec<Vec<&str>> = values
        .iter()
        .map(|group| group.iter().map(String::as_str).collect())
        .collect();
    filter(query, &values)
}

fn groups(entries: &[CommandEntry]) -> impl Iterator<Item = &CommandGroup> {
    entries
        .iter()
        .filter_map(|CommandEntry(entry)| match entry {
            Entry::Group(group) => Some(group),
            Entry::Empty(_) | Entry::Separator(_) => None,
        })
}

/// Whether each visible item is enabled, in list order.
fn enabled_items(entries: &[CommandEntry], visibility: &Visibility) -> Vec<bool> {
    groups(entries)
        .zip(&visibility.items)
        .flat_map(|(group, shown)| {
            group
                .items
                .iter()
                .zip(shown)
                .filter(|(_, shown)| **shown)
                .map(|(item, _)| !item.disabled)
        })
        .collect()
}

/// Renders the entries of a list in order and collects its visible items and rows.
struct ListWalk<'a> {
    parts: &'a Parts,
    visibility: &'a Visibility,
    selected: Option<usize>,
    group: usize,
    items: Vec<NavItem>,
    rows: Vec<ListRow>,
}

impl ListWalk<'_> {
    fn entry(&mut self, entry: Entry) -> Option<AnyElement> {
        match entry {
            Entry::Empty(empty) => self.visibility.empty.then(|| self.empty(empty)),
            Entry::Separator(_) => self.visibility.separators.then(|| self.separator()),
            Entry::Group(group) => {
                let ix = self.group;
                self.group += 1;
                self.visibility.groups[ix].then(|| self.group_element(group, ix))
            }
        }
    }

    fn empty(&self, empty: CommandEmpty) -> AnyElement {
        div()
            .flex()
            .justify_center()
            .py_6()
            .text_size(self.parts.theme.text_sm)
            .line_height(px(20.))
            .children(empty.children)
            .into_any_element()
    }

    fn separator(&mut self) -> AnyElement {
        self.rows.push(ListRow::Separator);
        div()
            .flex_shrink_0()
            .h(px(1.))
            .mx(px(-4.))
            .bg(self.parts.theme.border)
            .into_any_element()
    }

    fn group_element(&mut self, group: CommandGroup, ix: usize) -> AnyElement {
        let theme = &self.parts.theme;
        let shown = &self.visibility.items[ix];
        let heading = group.heading.map(|heading| {
            div()
                .px_2()
                .py_1p5()
                .text_size(theme.text_xs)
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .child(heading)
        });
        self.rows.push(ListRow::Group {
            heading: heading.is_some(),
            items: shown.iter().filter(|shown| **shown).count(),
        });
        let items: Vec<AnyElement> = group
            .items
            .into_iter()
            .zip(shown.clone())
            .filter(|(_, shown)| *shown)
            .map(|(item, _)| self.item(item))
            .collect();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .overflow_hidden()
            .p_1()
            .text_color(self.parts.theme.foreground)
            .children(heading)
            .children(items)
            .into_any_element()
    }

    fn item(&mut self, item: CommandItem) -> AnyElement {
        let ix = self.items.len();
        let enabled = !item.disabled;
        let selected = enabled && self.selected == Some(ix);
        self.items.push(NavItem {
            enabled,
            on_select: item.on_select.clone(),
        });
        let theme = &self.parts.theme;
        let colors = item_colors(selected, theme);
        let row = div()
            .id(item.id)
            .relative()
            .flex()
            .items_center()
            .gap_2()
            .rounded(item_radius(self.parts.in_dialog, theme))
            .px_2()
            .py_1p5()
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .cursor_default()
            .when_some(colors.background, |row, background| row.bg(background))
            .text_color(colors.foreground)
            .children(item.children.into_iter().map(item_child))
            .children(
                item.shortcut
                    .map(|shortcut| shortcut_element(shortcut, colors.shortcut, theme)),
            );
        if item.disabled {
            return row.opacity(0.5).into_any_element();
        }
        interactive(row, ix, &self.parts.state, item.on_select)
    }
}

/// A row that is selected under the pointer and calls `on_select` on a click.
fn interactive(
    row: Stateful<Div>,
    ix: usize,
    state: &Entity<CommandState>,
    on_select: Option<Activation>,
) -> AnyElement {
    let (hover, click) = (state.clone(), state.clone());
    row.on_mouse_move(move |_, _, cx| {
        hover.update(cx, |state, cx| {
            if state.select(ix) {
                cx.notify();
            }
        })
    })
    .on_click(move |_, window, cx| {
        click.update(cx, |state, cx| {
            if state.select(ix) {
                cx.notify();
            }
        });
        if let Some(handler) = &on_select {
            handler(window, cx);
        }
    })
    .into_any_element()
}

fn item_child(CommandItemChild(child): CommandItemChild) -> AnyElement {
    match child {
        ItemChild::Text(text) => text.into_any_element(),
        ItemChild::Icon(icon) => (*icon).size_4().flex_shrink_0().into_any_element(),
    }
}

/// The shortcut at the right end of an item, like `ml-auto`: it takes the free space and puts
/// its text at its right. An auto margin would lose the gap before the shortcut.
fn shortcut_element(shortcut: SharedString, color: Hsla, theme: &Theme) -> Div {
    div()
        .flex_grow()
        .flex()
        .justify_end()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .text_color(color)
        .child(shortcut)
}

/// The border of the search row: `input` at 30%, `ring` while the input has focus.
fn input_border(focused: bool, theme: &Theme) -> Hsla {
    if focused {
        theme.ring
    } else {
        theme.input.opacity(0.3)
    }
}

/// Colors of an item row and of its shortcut.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ItemColors {
    background: Option<Hsla>,
    foreground: Hsla,
    shortcut: Hsla,
}

/// The colors of an item, selected or not.
fn item_colors(selected: bool, theme: &Theme) -> ItemColors {
    if selected {
        ItemColors {
            background: Some(theme.muted),
            foreground: theme.foreground,
            shortcut: theme.foreground,
        }
    } else {
        ItemColors {
            background: None,
            foreground: theme.foreground,
            shortcut: theme.muted_foreground,
        }
    }
}

/// The corner radius of an item: `rounded-sm`, `rounded-lg` inside a dialog.
fn item_radius(in_dialog: bool, theme: &Theme) -> Pixels {
    if in_dialog {
        theme.radius_lg
    } else {
        theme.radius_sm
    }
}

/// The top margin of the dialog panel: a third of the window height (`top-1/3`).
fn dialog_top(viewport_height: Pixels) -> Pixels {
    viewport_height / 3.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let command = Command::new()
            .id("command")
            .max_w(px(384.))
            .child(CommandInput::new())
            .children([CommandList::new(), CommandList::new()]);
        assert_eq!(command.id, ElementId::Name("command".into()));
        assert!(!command.in_dialog);
        assert!(command.style.max_size.width.is_some());
        assert_eq!(command.children.len(), 3);

        let input = CommandInput::new().placeholder("Search");
        assert_eq!(input.placeholder, SharedString::from("Search"));

        let list = CommandList::new()
            .child(CommandEmpty::new())
            .children([CommandSeparator::new(), CommandSeparator::new()]);
        assert_eq!(list.entries.len(), 3);

        let empty = CommandEmpty::new().child("No results found.");
        assert_eq!(empty.children.len(), 1);

        let group = CommandGroup::new()
            .heading("Suggestions")
            .child(CommandItem::new())
            .children([CommandItem::new(), CommandItem::new()]);
        assert_eq!(group.heading, Some(SharedString::from("Suggestions")));
        assert_eq!(group.items.len(), 3);

        let item = CommandItem::new()
            .id("profile")
            .disabled(true)
            .shortcut("⌘P")
            .on_select(|_, _| {})
            .child(Icon::new(IconName::User))
            .children(["Profile"]);
        assert_eq!(item.id, ElementId::Name("profile".into()));
        assert!(item.disabled);
        assert_eq!(item.shortcut, Some(SharedString::from("⌘P")));
        assert!(item.on_select.is_some());
        assert_eq!(item.children.len(), 2);

        let dialog = CommandDialog::new()
            .id("dialog")
            .open(true)
            .on_close(|_, _| {})
            .child(Command::new());
        assert_eq!(dialog.id, ElementId::Name("dialog".into()));
        assert!(dialog.open);
        assert!(dialog.on_close.is_some());
        assert!(dialog.command.is_some());
    }

    #[test]
    fn defaults_are_closed_enabled_and_empty() {
        let dialog = CommandDialog::default();
        assert!(!dialog.open && dialog.on_close.is_none() && dialog.command.is_none());
        let item = CommandItem::default();
        assert!(!item.disabled && item.shortcut.is_none() && item.on_select.is_none());
        assert!(CommandGroup::new().heading.is_none());
        assert!(CommandInput::new().placeholder.is_empty());
    }

    #[test]
    fn item_value_is_its_text() {
        let item = CommandItem::new()
            .child(Icon::new(IconName::Smile))
            .child("Search")
            .child(String::from("Emoji"));
        assert_eq!(item.value(), "Search Emoji");
        assert_eq!(
            CommandItem::new().child(Icon::new(IconName::Smile)).value(),
            ""
        );
    }

    #[test]
    fn input_border_follows_focus() {
        let theme = Theme::light();
        assert_eq!(input_border(false, &theme), theme.input.opacity(0.3));
        assert_eq!(input_border(true, &theme), theme.ring);
    }

    #[test]
    fn item_colors_follow_selection() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(
                item_colors(true, &theme),
                ItemColors {
                    background: Some(theme.muted),
                    foreground: theme.foreground,
                    shortcut: theme.foreground,
                }
            );
            assert_eq!(
                item_colors(false, &theme),
                ItemColors {
                    background: None,
                    foreground: theme.foreground,
                    shortcut: theme.muted_foreground,
                }
            );
        }
    }

    #[test]
    fn item_radius_is_lg_in_a_dialog() {
        let theme = Theme::light();
        assert_eq!(item_radius(true, &theme), theme.radius_lg);
        assert_eq!(item_radius(false, &theme), theme.radius_sm);
    }

    #[test]
    fn dialog_top_is_a_third_of_the_viewport() {
        assert_eq!(dialog_top(px(900.)), px(300.));
        assert_eq!(dialog_top(px(600.)), px(200.));
    }
}
