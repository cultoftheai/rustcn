//! shadcn `<Select>`: a button that opens a list of options to pick one from.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Div, ElementId, Entity, FocusHandle, Hsla, KeyBinding, MouseButton, Pixels,
    SharedString, Size, Stateful, StyleRefinement, Window, anchored, div, point, prelude::*, px,
};

use crate::{
    components::{
        button_group::take_joint,
        native_select::{NativeSelectColors, colors, invalid_ring, list_shadow},
    },
    icon::{Icon, IconName},
    overlay::top_layer,
    theme::{ActiveTheme, Theme},
};

pub(crate) mod placement;
pub(crate) mod popup;

use placement::{Placement, placement};
use popup::{Activation, PopupEvent, PopupState, Rows, send};

gpui::actions!(select, [Close, SelectNext, SelectPrevious, Confirm]);

const KEY_CONTEXT: &str = "Select";
/// Height of an item: `py-1` around a 20px line.
const ITEM_HEIGHT: Pixels = px(28.);
/// Height of a label: `py-1` around a 16px line.
const LABEL_HEIGHT: Pixels = px(24.);
/// Height of a separator: `h-px my-1`.
const SEPARATOR_HEIGHT: Pixels = px(9.);
/// `p-1` of a group.
const GROUP_PADDING: Pixels = px(4.);

/// Binds escape, down, up, enter and space in the key context "Select" of an open list.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", Close, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("enter", Confirm, context),
        KeyBinding::new("space", Confirm, context),
    ]);
}

/// Height and radius of a [`SelectTrigger`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectSize {
    #[default]
    Default,
    Small,
}

/// Anything a [`SelectContent`] or a [`SelectGroup`] holds: a group, a label, an item or a
/// separator.
pub struct SelectEntry(Entry);

enum Entry {
    Group(SelectGroup),
    Label(SelectLabel),
    Item(SelectItem),
    Separator(SelectSeparator),
}

type ChangeHandler = dyn Fn(Option<SharedString>, &mut Window, &mut App);

/// A select. Its value is controlled: keep `value` in your view and update it in
/// [`Select::on_change`]. A click on its trigger opens the list of its items. Its id
/// defaults to the call site of [`Select::new`].
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    value: Option<SharedString>,
    disabled: bool,
    on_change: Option<Rc<ChangeHandler>>,
    trigger: Option<SelectTrigger>,
    content: Option<SelectContent>,
}

/// The button of a [`Select`]: it shows the label of the selected item, or the placeholder.
/// Its style sizes the select in the layout of its parent.
#[derive(Default)]
pub struct SelectTrigger {
    size: SelectSize,
    invalid: bool,
    placeholder: SharedString,
    style: StyleRefinement,
}

/// The list a [`Select`] opens. Its style applies to the list panel.
pub struct SelectContent {
    style: StyleRefinement,
    entries: Vec<SelectEntry>,
    align_item_with_trigger: bool,
}

/// A group of entries of a [`SelectContent`], padded by 4px.
#[derive(Default)]
pub struct SelectGroup {
    entries: Vec<SelectEntry>,
}

/// The muted title of a [`SelectGroup`].
#[derive(Default)]
pub struct SelectLabel {
    text: SharedString,
}

/// An option of a [`Select`]: a value and the label shown for it.
#[derive(Default)]
pub struct SelectItem {
    value: Option<SharedString>,
    label: SharedString,
    disabled: bool,
}

/// A line between the entries of a [`SelectContent`].
#[derive(Default)]
pub struct SelectSeparator;

impl_styled!(SelectTrigger, SelectContent);

/// Implements `From<part>` for [`SelectEntry`].
macro_rules! entries {
    ($($part:ident => $variant:ident),* $(,)?) => {$(
        impl From<$part> for SelectEntry {
            fn from(part: $part) -> Self {
                Self(Entry::$variant(part))
            }
        }
    )*};
}

entries!(
    SelectGroup => Group,
    SelectLabel => Label,
    SelectItem => Item,
    SelectSeparator => Separator,
);

impl Default for Select {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Select {
    /// An enabled select with the value `None`, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: None,
            disabled: false,
            on_change: None,
            trigger: None,
            content: None,
        }
    }

    /// Overrides the element id, which also keys the open state of the list.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The value of the selected item. `None` selects the item without value.
    pub fn value(mut self, value: Option<SharedString>) -> Self {
        self.value = value;
        self
    }

    /// Called with the value of the item the user chooses.
    pub fn on_change(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Disables the select: half opacity, and a click does not open the list.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the trigger.
    pub fn trigger(mut self, trigger: SelectTrigger) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Sets the list.
    pub fn child(mut self, content: SelectContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl SelectTrigger {
    /// A default-sized, valid trigger without placeholder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the size. shadcn names it size, so it hides `Styled::size`, like `Button::size`.
    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    /// Shows the trigger as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The muted text shown when no item has the value of the select.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl Default for SelectContent {
    fn default() -> Self {
        Self {
            style: StyleRefinement::default(),
            entries: Vec::new(),
            align_item_with_trigger: true,
        }
    }
}

impl SelectContent {
    /// An empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the list so that the selected item is over the trigger when `true` (the
    /// default), or always below the trigger when `false`.
    pub fn align_item_with_trigger(mut self, align: bool) -> Self {
        self.align_item_with_trigger = align;
        self
    }

    /// Adds a group, a label, an item or a separator.
    pub fn child(mut self, entry: impl Into<SelectEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds groups, labels, items or separators.
    pub fn children(mut self, entries: impl IntoIterator<Item = impl Into<SelectEntry>>) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl SelectGroup {
    /// An empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a label, an item, a separator or a group.
    pub fn child(mut self, entry: impl Into<SelectEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds labels, items, separators or groups.
    pub fn children(mut self, entries: impl IntoIterator<Item = impl Into<SelectEntry>>) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl SelectLabel {
    /// A label without text.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text. A text child in `markup!` calls it:
    /// `<SelectLabel>"Fruits"</SelectLabel>`.
    pub fn child(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
}

impl SelectItem {
    /// An enabled item with the value `None` and an empty label.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value reported to [`Select::on_change`] when the item is chosen.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Disables the item: half opacity, and it cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the label, shown in the list and in the trigger when the item is selected. A text
    /// child in `markup!` calls it: `<SelectItem value="apple">"Apple"</SelectItem>`.
    pub fn child(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl SelectSeparator {
    /// A separator.
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopupState::new(cx));
        let trigger = self.trigger.unwrap_or_default();
        let content = self.content.unwrap_or_default();
        let selected = remember_initial_highlight(&state, &content.entries, &self.value, cx);
        let open = state.read(cx).open && !self.disabled;
        let colors = colors(trigger.invalid, &theme);
        let metrics = metrics(trigger.size, &theme);
        let (text, muted) = trigger_text(&content.entries, &self.value, &trigger.placeholder);
        let mut trigger_box = trigger_box(&self.id, metrics, colors, &theme)
            .when_some(take_joint(cx), |trigger_box, joint| {
                joint.apply(trigger_box)
            })
            .child(value_text(text, muted, &theme))
            .child(chevron(&theme));
        if !self.disabled {
            trigger_box = clickable(trigger_box, &state, colors.hover_background);
        }
        let popup = open.then(|| {
            let list = List::new(&self.id, &state, self.on_change, selected, &theme, cx);
            list.popup(content, window, cx)
        });
        root(&state, self.disabled, &trigger.style, cx)
            .child(trigger_box)
            .when_some(colors.ring, |root, ring| {
                root.child(invalid_ring(ring, metrics.radius))
            })
            .children(popup.into_iter().flatten())
    }
}

/// The box the user style sizes. It records the bounds of the trigger, which the list opens
/// against.
fn root(state: &Entity<PopupState>, disabled: bool, style: &StyleRefinement, cx: &App) -> Div {
    let bounds = state.read(cx).trigger_bounds.clone();
    let mut root = div()
        .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
        .relative()
        .flex()
        .when(disabled, |root| root.opacity(0.5));
    root.style().refine(style);
    root
}

/// Stores the item the list highlights when it opens, the selected item when it is enabled,
/// and returns the index of the selected item.
fn remember_initial_highlight(
    state: &Entity<PopupState>,
    entries: &[SelectEntry],
    value: &Option<SharedString>,
    cx: &mut App,
) -> Option<usize> {
    let items = items(entries);
    let selected = selected_index(&items, value);
    let initial = selected.filter(|&ix| !items[ix].disabled);
    state.update(cx, |state, _| state.initial_highlight = initial);
    selected
}

/// The bordered box of the trigger: `h-8` or `h-7`, `pl-2.5 pr-2`, `gap-1.5`, `text-sm`.
fn trigger_box(
    id: &ElementId,
    metrics: SelectMetrics,
    colors: NativeSelectColors,
    theme: &Theme,
) -> Stateful<Div> {
    div()
        .id(id.clone())
        .flex()
        .items_center()
        .justify_between()
        .gap_1p5()
        .w_full()
        .h(metrics.height)
        .pl_2p5()
        .pr_2()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .rounded(metrics.radius)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .whitespace_nowrap()
        .cursor_default()
}

/// Opens or closes the list on a click, with the dark mode hover background.
fn clickable(
    trigger: Stateful<Div>,
    state: &Entity<PopupState>,
    hover: Option<Hsla>,
) -> Stateful<Div> {
    let state = state.clone();
    trigger
        .when_some(hover, |trigger, hover| {
            trigger.hover(move |style| style.bg(hover))
        })
        .on_click(move |_, window, cx| send(&state, PopupEvent::TriggerClicked, window, cx))
}

/// The label of the selected item or the placeholder, cut with an ellipsis, muted while the
/// value is `None`.
fn value_text(text: SharedString, muted: bool, theme: &Theme) -> Div {
    div()
        .flex_grow()
        .min_w_0()
        .truncate()
        .when(muted, |value| value.text_color(theme.muted_foreground))
        .child(text)
}

fn chevron(theme: &Theme) -> Icon {
    Icon::new(IconName::ChevronDown)
        .flex_none()
        .text_color(theme.muted_foreground)
}

/// Every item, in document order, through groups.
fn items(entries: &[SelectEntry]) -> Vec<&SelectItem> {
    let mut items = Vec::new();
    collect_items(entries, &mut items);
    items
}

fn collect_items<'a>(entries: &'a [SelectEntry], items: &mut Vec<&'a SelectItem>) {
    for SelectEntry(entry) in entries {
        match entry {
            Entry::Group(group) => collect_items(&group.entries, items),
            Entry::Item(item) => items.push(item),
            Entry::Label(_) | Entry::Separator(_) => {}
        }
    }
}

/// The index of the first item whose value is `value`.
fn selected_index(items: &[&SelectItem], value: &Option<SharedString>) -> Option<usize> {
    items.iter().position(|item| item.value == *value)
}

/// The text of the trigger, the label of the selected item or else the placeholder, and
/// whether it is muted, which it is while the value is `None`.
fn trigger_text(
    entries: &[SelectEntry],
    value: &Option<SharedString>,
    placeholder: &SharedString,
) -> (SharedString, bool) {
    let items = items(entries);
    let text = selected_index(&items, value)
        .map(|ix| items[ix].label.clone())
        .unwrap_or_else(|| placeholder.clone());
    (text, value.is_none())
}

/// The top of each item inside the list, in document order, and the height of the list.
fn item_tops(entries: &[SelectEntry]) -> (Vec<Pixels>, Pixels) {
    let mut tops = Vec::new();
    let height = stack(entries, px(0.), &mut tops);
    (tops, height)
}

/// Lays `entries` out from `top` down, collects the top of each item into `tops` and
/// returns the bottom of the last entry.
fn stack(entries: &[SelectEntry], top: Pixels, tops: &mut Vec<Pixels>) -> Pixels {
    entries
        .iter()
        .fold(top, |y, SelectEntry(entry)| match entry {
            Entry::Group(group) => stack(&group.entries, y + GROUP_PADDING, tops) + GROUP_PADDING,
            Entry::Label(_) => y + LABEL_HEIGHT,
            Entry::Item(_) => {
                tops.push(y);
                y + ITEM_HEIGHT
            }
            Entry::Separator(_) => y + SEPARATOR_HEIGHT,
        })
}

fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// What the rows of an open list share while they render.
struct List {
    id: ElementId,
    state: Entity<PopupState>,
    on_change: Option<Rc<ChangeHandler>>,
    selected: Option<usize>,
    highlighted: Option<usize>,
    theme: Theme,
    /// What choosing each rendered item does; `None` for a disabled item.
    items: Vec<Option<Activation>>,
}

impl List {
    fn new(
        id: &ElementId,
        state: &Entity<PopupState>,
        on_change: Option<Rc<ChangeHandler>>,
        selected: Option<usize>,
        theme: &Theme,
        cx: &App,
    ) -> Self {
        Self {
            id: id.clone(),
            state: state.clone(),
            on_change,
            selected,
            highlighted: state.read(cx).highlighted,
            theme: theme.clone(),
            items: Vec::new(),
        }
    }

    /// The outside click layer and the placed list panel. Nothing until the trigger bounds
    /// are known.
    fn popup(
        mut self,
        content: SelectContent,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let Some(trigger) = self.state.read(cx).trigger_bounds.get() else {
            window.request_animation_frame();
            return Vec::new();
        };
        let viewport = window.viewport_size();
        let (tops, list_height) = item_tops(&content.entries);
        let selected_top = self
            .selected
            .filter(|_| content.align_item_with_trigger)
            .and_then(|ix| tops.get(ix).copied());
        let placed = placement(trigger, viewport, list_height, selected_top);
        self.scroll_to_start(&placed, cx);
        let SelectContent { style, entries, .. } = content;
        let rows = self.entries(entries);
        let panel = self.panel(&placed, &style, cx).children(rows);
        let catcher = outside_click_catcher(&self.state, viewport);
        self.remember_rows(tops, list_height.min(placed.max_height), cx);
        vec![
            catcher,
            top_layer(
                anchored()
                    .position(placed.origin)
                    .snap_to_window_with_margin(px(5.))
                    .child(panel),
            )
            .with_priority(2)
            .into_any_element(),
        ]
    }

    /// Sets the first scroll offset of a list that just opened.
    fn scroll_to_start(&self, placed: &Placement, cx: &mut App) {
        self.state.update(cx, |state, _| {
            if std::mem::take(&mut state.scroll_pending) {
                state.scroll.set_offset(point(px(0.), -placed.scroll));
            }
        });
    }

    /// Keeps what the keyboard needs: the item activations and their tops.
    fn remember_rows(self, tops: Vec<Pixels>, view_height: Pixels, cx: &mut App) {
        self.state.update(cx, |state, _| {
            state.rows = Rows {
                items: self.items,
                tops,
                view_height,
            }
        });
    }

    /// `bg-popover text-popover-foreground ring-1 ring-foreground/10 shadow-md rounded-lg`, as
    /// wide as the placement and scrolling past its maximum height.
    fn panel(&self, placed: &Placement, style: &StyleRefinement, cx: &App) -> Stateful<Div> {
        let theme = &self.theme;
        let state = self.state.read(cx);
        let mut panel = div()
            .id(child_id(&self.id, "content"))
            .occlude()
            .flex()
            .flex_col()
            .w(placed.width)
            .max_h(placed.max_height)
            .overflow_y_scroll()
            .track_scroll(&state.scroll)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .rounded(theme.radius_lg)
            .shadow(list_shadow(theme));
        panel.style().refine(style);
        self.keyboard(panel, &state.handle)
    }

    /// The key context, focus and keyboard actions of the panel.
    fn keyboard(&self, panel: Stateful<Div>, handle: &FocusHandle) -> Stateful<Div> {
        let (escape, next, previous, confirm) = (
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
        );
        panel
            .key_context(KEY_CONTEXT)
            .track_focus(handle)
            .on_action(move |_: &Close, window, cx| send(&escape, PopupEvent::Escape, window, cx))
            .on_action(move |_: &SelectNext, _, cx| step(&next, true, cx))
            .on_action(move |_: &SelectPrevious, _, cx| step(&previous, false, cx))
            .on_action(move |_: &Confirm, window, cx| {
                if let Some(activate) = confirm.read(cx).confirm() {
                    activate(window, cx);
                }
            })
    }

    fn entries(&mut self, entries: Vec<SelectEntry>) -> Vec<AnyElement> {
        entries
            .into_iter()
            .map(|SelectEntry(entry)| self.entry(entry))
            .collect()
    }

    fn entry(&mut self, entry: Entry) -> AnyElement {
        match entry {
            Entry::Group(group) => {
                let rows = self.entries(group.entries);
                div()
                    .flex()
                    .flex_col()
                    .p_1()
                    .children(rows)
                    .into_any_element()
            }
            Entry::Label(label) => label_row(label.text, &self.theme),
            Entry::Item(item) => self.item(item),
            Entry::Separator(_) => separator(&self.theme),
        }
    }

    fn item(&mut self, item: SelectItem) -> AnyElement {
        let ix = self.items.len();
        let activation = (!item.disabled).then(|| self.choose(item.value));
        self.items.push(activation.clone());
        let highlighted = activation.is_some() && self.highlighted == Some(ix);
        let row = item_row(
            child_id(&self.id, format!("item-{ix}")),
            item.label,
            highlighted,
            self.selected == Some(ix),
            &self.theme,
        );
        match activation {
            Some(activation) => self.interactive(row, ix, activation),
            None => row.opacity(0.5).into_any_element(),
        }
    }

    /// Closes the list and reports `value`.
    fn choose(&self, value: Option<SharedString>) -> Activation {
        let state = self.state.clone();
        let on_change = self.on_change.clone();
        Rc::new(move |window, cx| {
            send(&state, PopupEvent::ItemChosen, window, cx);
            if let Some(on_change) = &on_change {
                on_change(value.clone(), window, cx);
            }
        })
    }

    /// A row that highlights while hovered and runs `activation` on a click.
    fn interactive(&self, row: Stateful<Div>, ix: usize, activation: Activation) -> AnyElement {
        let state = self.state.clone();
        row.on_hover(move |hovered, _, cx| {
            state.update(cx, |state, cx| {
                state.hover(ix, *hovered);
                cx.notify();
            })
        })
        .on_click(move |_, window, cx| activation(window, cx))
        .into_any_element()
    }
}

fn step(state: &Entity<PopupState>, forward: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.step(forward);
        cx.notify();
    })
}

/// A transparent layer over the window, below the list: a mouse down on it closes the list.
fn outside_click_catcher(state: &Entity<PopupState>, viewport: Size<Pixels>) -> AnyElement {
    let close = |state: Entity<PopupState>| {
        move |_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
            send(&state, PopupEvent::ClickedOutside, window, cx)
        }
    };
    let layer = div()
        .w(viewport.width)
        .h(viewport.height)
        .occlude()
        .on_mouse_down(MouseButton::Left, close(state.clone()))
        .on_mouse_down(MouseButton::Right, close(state.clone()));
    top_layer(anchored().position(point(px(0.), px(0.))).child(layer))
        .with_priority(1)
        .into_any_element()
}

/// `text-muted-foreground px-1.5 py-1 text-xs`.
fn label_row(text: SharedString, theme: &Theme) -> AnyElement {
    div()
        .px_1p5()
        .py_1()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .text_color(theme.muted_foreground)
        .whitespace_nowrap()
        .child(text)
        .into_any_element()
}

/// `bg-border my-1 h-px`.
fn separator(theme: &Theme) -> AnyElement {
    div()
        .w_full()
        .h(px(1.))
        .my_1()
        .bg(theme.border)
        .into_any_element()
}

/// `gap-1.5 rounded-md py-1 pr-8 pl-1.5 text-sm`, with the accent colors when highlighted and
/// the check when selected.
fn item_row(
    id: ElementId,
    label: SharedString,
    highlighted: bool,
    selected: bool,
    theme: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .w_full()
        .items_center()
        .gap_1p5()
        .rounded(theme.radius_md)
        .py_1()
        .pr_8()
        .pl_1p5()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .cursor_default()
        .when(highlighted, |row| {
            row.bg(theme.accent).text_color(theme.accent_foreground)
        })
        .child(
            div()
                .flex()
                .flex_1()
                .flex_shrink_0()
                .gap_2()
                .whitespace_nowrap()
                .child(label),
        )
        .when(selected, |row| row.child(check_indicator()))
}

/// `absolute right-2 flex size-4 items-center justify-center` with a check.
fn check_indicator() -> Div {
    div()
        .absolute()
        .right_2()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::Check))
}

/// Height and radius of the trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SelectMetrics {
    height: Pixels,
    radius: Pixels,
}

/// `h-8 rounded-lg`, and `h-7 rounded-[min(var(--radius-md),10px)]` when small.
fn metrics(size: SelectSize, theme: &Theme) -> SelectMetrics {
    match size {
        SelectSize::Default => SelectMetrics {
            height: px(32.),
            radius: theme.radius_lg,
        },
        SelectSize::Small => SelectMetrics {
            height: px(28.),
            radius: theme.radius_md.min(px(10.)),
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::Styled;

    use super::*;

    fn item(value: &'static str, label: &'static str) -> SelectItem {
        SelectItem::new().value(value).child(label)
    }

    #[test]
    fn setters_store_values() {
        let select = Select::new()
            .id("fruit")
            .value(Some("apple".into()))
            .disabled(true)
            .on_change(|_, _, _| {})
            .trigger(SelectTrigger::new())
            .child(SelectContent::new());
        assert_eq!(select.id, ElementId::Name("fruit".into()));
        assert_eq!(select.value, Some(SharedString::from("apple")));
        assert!(select.disabled);
        assert!(select.on_change.is_some());
        assert!(select.trigger.is_some());
        assert!(select.content.is_some());

        let trigger = SelectTrigger::new()
            .size(SelectSize::Small)
            .invalid(true)
            .placeholder("Theme")
            .w_full();
        assert_eq!(trigger.size, SelectSize::Small);
        assert!(trigger.invalid);
        assert_eq!(trigger.placeholder, SharedString::from("Theme"));
        assert!(trigger.style.size.width.is_some());

        let content = SelectContent::new()
            .child(SelectSeparator::new())
            .children([item("a", "A"), item("b", "B")])
            .mt_2();
        assert_eq!(content.entries.len(), 3);
        assert!(content.style.margin.top.is_some());

        let group = SelectGroup::new()
            .child(SelectLabel::new().child("Fruits"))
            .children([item("a", "A")]);
        assert_eq!(group.entries.len(), 2);

        assert_eq!(
            SelectLabel::new().child("Fruits").text,
            SharedString::from("Fruits")
        );

        let item = SelectItem::new().value("a").disabled(true).child("A");
        assert_eq!(item.value, Some(SharedString::from("a")));
        assert_eq!(item.label, SharedString::from("A"));
        assert!(item.disabled);
    }

    #[test]
    fn content_aligns_the_selected_item_with_the_trigger_by_default() {
        assert!(SelectContent::new().align_item_with_trigger);
        assert!(
            !SelectContent::new()
                .align_item_with_trigger(false)
                .align_item_with_trigger
        );
    }

    #[test]
    fn defaults() {
        let select = Select::new();
        assert_eq!(select.value, None);
        assert!(!select.disabled);
        assert!(select.on_change.is_none());
        assert!(select.trigger.is_none());
        assert!(select.content.is_none());
        assert_ne!(Select::new().id, Select::default().id);

        let trigger = SelectTrigger::new();
        assert_eq!(trigger.size, SelectSize::Default);
        assert!(!trigger.invalid);
        assert_eq!(trigger.placeholder, SharedString::default());

        let item = SelectItem::new();
        assert_eq!(item.value, None);
        assert_eq!(item.label, SharedString::default());
        assert!(!item.disabled);
    }

    #[test]
    fn trigger_text_is_the_selected_label_or_the_placeholder() {
        let with_empty: Vec<SelectEntry> = vec![
            SelectGroup::new()
                .child(SelectItem::new().child("Select a fruit"))
                .child(item("apple", "Apple"))
                .into(),
        ];
        let placeholder = SharedString::from("Theme");
        assert_eq!(
            trigger_text(&with_empty, &Some("apple".into()), &placeholder),
            ("Apple".into(), false)
        );
        assert_eq!(
            trigger_text(&with_empty, &None, &placeholder),
            ("Select a fruit".into(), true)
        );
        let without_empty: Vec<SelectEntry> = vec![item("apple", "Apple").into()];
        assert_eq!(
            trigger_text(&without_empty, &None, &placeholder),
            ("Theme".into(), true)
        );
        assert_eq!(
            trigger_text(&without_empty, &Some("kiwi".into()), &placeholder),
            ("Theme".into(), false)
        );
    }

    #[test]
    fn item_tops_follow_the_row_heights() {
        let entries: Vec<SelectEntry> = vec![
            SelectGroup::new()
                .child(SelectLabel::new().child("Fruits"))
                .child(item("apple", "Apple"))
                .child(item("banana", "Banana"))
                .into(),
            SelectSeparator::new().into(),
            SelectGroup::new()
                .child(SelectLabel::new().child("Vegetables"))
                .child(item("carrot", "Carrot"))
                .into(),
        ];
        assert_eq!(
            item_tops(&entries),
            (vec![px(28.), px(56.), px(125.)], px(157.))
        );
        let flat: Vec<SelectEntry> = vec![item("a", "A").into(), item("b", "B").into()];
        assert_eq!(item_tops(&flat), (vec![px(0.), px(28.)], px(56.)));
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        assert_eq!(
            metrics(SelectSize::Default, &theme),
            SelectMetrics {
                height: px(32.),
                radius: px(10.),
            }
        );
        assert_eq!(
            metrics(SelectSize::Small, &theme),
            SelectMetrics {
                height: px(28.),
                radius: px(8.),
            }
        );
    }
}
