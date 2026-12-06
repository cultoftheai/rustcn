//! shadcn `<Combobox>`: a text field that filters a list of items to pick one or more from.

mod placement;
mod popup;

use std::{cell::RefCell, panic::Location, rc::Rc};

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, DefiniteLength, Div, ElementId, Entity, Focusable,
    FontWeight, Hsla, InteractiveElement, KeyBinding, Length, MouseButton, Pixels, SharedString,
    Stateful, StyleRefinement, Window, anchored, div, prelude::*, px,
};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        input::{self, Input, InputState},
        input_group::{
            InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton,
            InputGroupButtonSize, InputGroupInput,
        },
        native_select::{invalid_ring, list_shadow},
    },
    icon::{Icon, IconName},
    overlay::top_layer,
    theme::{ActiveTheme, Theme},
};
use placement::{Placement, content_width, placement};
use popup::{
    Activation, AnchorKind, ComboboxState, Mode, PopupEvent, chose, chosen, matches, send,
};

gpui::actions!(combobox, [Close, SelectNext, SelectPrevious, Confirm]);

const KEY_CONTEXT: &str = "Combobox";

/// Binds escape, down, up and enter in the key context "Combobox" of a combobox field or list.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", Close, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("enter", Confirm, context),
    ]);
}

/// A group, a label, an item or a separator of a [`ComboboxContent`] or a [`ComboboxGroup`].
pub struct ComboboxEntry(Entry);

enum Entry {
    Group(ComboboxGroup),
    Label(ComboboxLabel),
    Item(ComboboxItem),
    Separator(ComboboxSeparator),
}

/// What the list of a [`Combobox`] opens against.
enum Anchor {
    Input(ComboboxInput),
    Chips(ComboboxChips),
    Trigger(ComboboxTrigger),
}

type ChangeHandler = dyn Fn(Vec<SharedString>, &mut Window, &mut App);

/// A combobox. Its value is controlled: keep `value` in your view and update it in
/// [`Combobox::on_change`]. Typing in its field opens the list and filters its items. Its id
/// defaults to the call site of [`Combobox::new`].
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    value: Vec<SharedString>,
    multiple: bool,
    auto_highlight: bool,
    on_change: Option<Rc<ChangeHandler>>,
    anchor: Option<Anchor>,
    content: Option<ComboboxContent>,
}

/// The input group of a [`Combobox`]: the text field, the chevron or the clear button, and the
/// addons of the user.
pub struct ComboboxInput {
    placeholder: SharedString,
    show_trigger: bool,
    show_clear: bool,
    disabled: bool,
    invalid: bool,
    addons: Vec<InputGroupAddon>,
    style: StyleRefinement,
}

/// The chips box of a multiple [`Combobox`]: one chip per selected value, then a text input.
/// Its style sizes the combobox in the layout of its parent.
pub struct ComboboxChips {
    placeholder: SharedString,
    show_remove: bool,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

/// An outline button that shows the label of the selected item and opens the list.
#[derive(Default)]
pub struct ComboboxTrigger {
    style: StyleRefinement,
}

/// The list a [`Combobox`] opens. Its style applies to the list panel.
#[derive(Default)]
pub struct ComboboxContent {
    empty: SharedString,
    input: Option<ComboboxInput>,
    align_offset: Pixels,
    entries: Vec<ComboboxEntry>,
    style: StyleRefinement,
}

/// A group of entries of a [`ComboboxContent`]. It hides when none of its items matches.
#[derive(Default)]
pub struct ComboboxGroup {
    entries: Vec<ComboboxEntry>,
}

/// The muted title of a [`ComboboxGroup`].
#[derive(Default)]
pub struct ComboboxLabel {
    text: SharedString,
}

/// An option of a [`Combobox`]: a value, the label the field shows and the filter matches,
/// and optional content shown in the row instead of the label.
#[derive(Default)]
pub struct ComboboxItem {
    value: SharedString,
    label: SharedString,
    disabled: bool,
    content: Option<AnyElement>,
}

/// A line between the entries of a [`ComboboxContent`].
#[derive(Default)]
pub struct ComboboxSeparator;

impl_styled!(
    ComboboxInput,
    ComboboxChips,
    ComboboxTrigger,
    ComboboxContent
);

/// Implements `From<part>` for [`ComboboxEntry`].
macro_rules! entries {
    ($($part:ident => $variant:ident),* $(,)?) => {$(
        impl From<$part> for ComboboxEntry {
            fn from(part: $part) -> Self {
                Self(Entry::$variant(part))
            }
        }
    )*};
}

entries!(
    ComboboxGroup => Group,
    ComboboxLabel => Label,
    ComboboxItem => Item,
    ComboboxSeparator => Separator,
);

impl Default for Combobox {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Combobox {
    /// A single combobox with an empty value, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: Vec::new(),
            multiple: false,
            auto_highlight: false,
            on_change: None,
            anchor: None,
            content: None,
        }
    }

    /// Overrides the element id, which also keys the open state and the text of the field.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The values of the selected items. A single combobox reads only the first one.
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = value.into_iter().map(Into::into).collect();
        self
    }

    /// Lets the user select several items: a choice adds or removes its value and keeps the
    /// list open.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Highlights the first shown item when the list opens and when the query changes, so
    /// Enter chooses it.
    pub fn auto_highlight(mut self, auto_highlight: bool) -> Self {
        self.auto_highlight = auto_highlight;
        self
    }

    /// Called with the new value when the user chooses an item, removes a chip or clears.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Opens the list against an input group. This is the default.
    pub fn input(mut self, input: ComboboxInput) -> Self {
        self.anchor = Some(Anchor::Input(input));
        self
    }

    /// Opens the list against a chips box, for a multiple combobox.
    pub fn chips(mut self, chips: ComboboxChips) -> Self {
        self.anchor = Some(Anchor::Chips(chips));
        self
    }

    /// Opens the list from a button. Put the text field inside the list with
    /// [`ComboboxContent::input`].
    pub fn trigger(mut self, trigger: ComboboxTrigger) -> Self {
        self.anchor = Some(Anchor::Trigger(trigger));
        self
    }

    /// Sets the list.
    pub fn child(mut self, content: ComboboxContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl Default for ComboboxInput {
    fn default() -> Self {
        Self {
            placeholder: SharedString::default(),
            show_trigger: true,
            show_clear: false,
            disabled: false,
            invalid: false,
            addons: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ComboboxInput {
    /// An enabled, valid input with the chevron and without placeholder.
    pub fn new() -> Self {
        Self::default()
    }

    /// The muted text shown while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shows the chevron button that opens and closes the list. `true` by default.
    pub fn show_trigger(mut self, show: bool) -> Self {
        self.show_trigger = show;
        self
    }

    /// Shows a button that clears the value, in place of the chevron, while the value is not
    /// empty.
    pub fn show_clear(mut self, show: bool) -> Self {
        self.show_clear = show;
        self
    }

    /// Disables the field and its buttons: the list never opens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the input group as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Adds an addon to the input group, placed by its align.
    pub fn child(mut self, addon: InputGroupAddon) -> Self {
        self.addons.push(addon);
        self
    }
}

impl Default for ComboboxChips {
    fn default() -> Self {
        Self {
            placeholder: SharedString::default(),
            show_remove: true,
            disabled: false,
            invalid: false,
            style: StyleRefinement::default(),
        }
    }
}

impl ComboboxChips {
    /// An enabled, valid chips box whose chips have a remove button.
    pub fn new() -> Self {
        Self::default()
    }

    /// The muted text shown while the text input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shows the remove button of each chip. `true` by default.
    pub fn show_remove(mut self, show: bool) -> Self {
        self.show_remove = show;
        self
    }

    /// Disables the text input and the chips: the list never opens and chips stay.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the box as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl ComboboxTrigger {
    /// An outline trigger button.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ComboboxContent {
    /// An empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// The muted text shown when no item matches the query.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    /// Puts a search field at the top of the list, for a combobox opened by a trigger.
    pub fn input(mut self, input: ComboboxInput) -> Self {
        self.input = Some(input);
        self
    }

    /// Moves the list right (or left, when negative) from the left edge of its anchor.
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    /// Adds a group, a label, an item or a separator.
    pub fn child(mut self, entry: impl Into<ComboboxEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds groups, labels, items or separators.
    pub fn children(mut self, entries: impl IntoIterator<Item = impl Into<ComboboxEntry>>) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl ComboboxGroup {
    /// An empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a label, an item, a separator or a group.
    pub fn child(mut self, entry: impl Into<ComboboxEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds labels, items, separators or groups.
    pub fn children(mut self, entries: impl IntoIterator<Item = impl Into<ComboboxEntry>>) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl ComboboxLabel {
    /// A label without text.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text. A text child in `markup!` calls it:
    /// `<ComboboxLabel>"Europe"</ComboboxLabel>`.
    pub fn child(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
}

impl ComboboxItem {
    /// An enabled item with the value `""` and an empty label.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value reported to [`Combobox::on_change`] when the item is chosen.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Disables the item: half opacity, and it cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the label: shown in the row, matched by the query and shown in the field when the
    /// item is selected. A text child in `markup!` calls it.
    pub fn child(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Shows `content` in the row instead of the label.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl ComboboxSeparator {
    /// A separator.
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| ComboboxState::new(cx));
        let mut anchor = self.anchor.unwrap_or(Anchor::Input(ComboboxInput::new()));
        let content = self.content.unwrap_or_default();
        let disabled = anchor.disabled();
        let mode = Mode {
            anchor: anchor.kind(),
            search: content.input.is_some(),
            multiple: self.multiple,
            auto_highlight: self.auto_highlight,
        };
        state.update(cx, |state, _| state.mode = mode);
        sync_field(&state, &content.entries, &self.value, cx);
        let open = state.read(cx).open && !disabled;
        let combobox = Shared {
            id: self.id,
            state: state.clone(),
            value: self.value,
            multiple: self.multiple,
            on_change: self.on_change,
            theme: cx.theme().clone(),
        };
        let label = closed_text(&content.entries, &combobox.value, false);
        let chips = matches!(anchor, Anchor::Chips(_));
        let root_style = anchor.root_style();
        let anchor = combobox.anchor(anchor, open, label, &content.entries, window, cx);
        let popup = open.then(|| combobox.popup(content, chips, window, cx));
        root(anchor, &combobox, mode.anchor, disabled, &root_style, cx).children(popup.flatten())
    }
}

impl Anchor {
    fn kind(&self) -> AnchorKind {
        match self {
            Self::Input(_) => AnchorKind::Input,
            Self::Chips(_) => AnchorKind::Chips,
            Self::Trigger(_) => AnchorKind::Trigger,
        }
    }

    /// The user style of a chips box, which sizes the combobox like the style of a
    /// `SelectTrigger`.
    fn root_style(&mut self) -> StyleRefinement {
        match self {
            Self::Chips(chips) => std::mem::take(&mut chips.style),
            Self::Input(_) | Self::Trigger(_) => StyleRefinement::default(),
        }
    }

    fn disabled(&self) -> bool {
        match self {
            Self::Input(input) => input.disabled,
            Self::Chips(chips) => chips.disabled,
            Self::Trigger(_) => false,
        }
    }
}

/// Puts the label of the selected item in the field of a closed single combobox, when the
/// value changed since the field last showed it.
fn sync_field(
    state: &Entity<ComboboxState>,
    entries: &[ComboboxEntry],
    value: &[SharedString],
    cx: &mut App,
) {
    let (stale, input) = {
        let state = state.read(cx);
        let stale = !state.open
            && state.mode.label_in_field()
            && state.shown_value.as_deref() != Some(value);
        (stale, state.input.clone())
    };
    if !stale {
        return;
    }
    let text = closed_text(entries, value, false);
    state.update(cx, |state, _| state.shown_value = Some(value.to_vec()));
    input.update(cx, |input, cx| input.set_text(text, cx));
}

/// The wrapper of the anchor: it records the anchor bounds, which the list opens against, and
/// takes the keys of its field. A left mouse up on an input or a chips box opens the list,
/// unless a button inside took it.
fn root(
    anchor: AnyElement,
    combobox: &Shared,
    kind: AnchorKind,
    disabled: bool,
    style: &StyleRefinement,
    cx: &App,
) -> Div {
    let bounds = combobox.state.read(cx).anchor_bounds.clone();
    let state = combobox.state.clone();
    let mut root = div()
        .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
        .relative()
        .flex();
    root.style().refine(style);
    let root = root.child(anchor);
    if disabled {
        return root;
    }
    keyboard(root, &combobox.state).when(kind != AnchorKind::Trigger, |root| {
        root.on_mouse_up(MouseButton::Left, move |_, window, cx| {
            if !window.default_prevented() {
                send(&state, PopupEvent::InputPressed, window, cx);
            }
        })
    })
}

/// The key context and the keyboard actions of a field or of the list.
fn keyboard<E: InteractiveElement>(element: E, state: &Entity<ComboboxState>) -> E {
    let (escape, next, previous, confirm) =
        (state.clone(), state.clone(), state.clone(), state.clone());
    element
        .key_context(KEY_CONTEXT)
        .on_action(move |_: &Close, window, cx| send(&escape, PopupEvent::Escape, window, cx))
        .on_action(move |_: &SelectNext, window, cx| {
            if next.read(cx).open {
                step(&next, true, cx);
            } else {
                send(&next, PopupEvent::Down, window, cx);
            }
        })
        .on_action(move |_: &SelectPrevious, _, cx| {
            if previous.read(cx).open {
                step(&previous, false, cx);
            }
        })
        .on_action(move |_: &Confirm, window, cx| {
            if let Some(activate) = confirm.read(cx).confirm() {
                activate(window, cx);
            }
        })
}

fn step(state: &Entity<ComboboxState>, forward: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.step(forward);
        cx.notify();
    })
}

/// Every item, in document order, through groups.
fn items(entries: &[ComboboxEntry]) -> Vec<&ComboboxItem> {
    let mut items = Vec::new();
    collect_items(entries, &mut items);
    items
}

fn collect_items<'a>(entries: &'a [ComboboxEntry], items: &mut Vec<&'a ComboboxItem>) {
    for ComboboxEntry(entry) in entries {
        match entry {
            Entry::Group(group) => collect_items(&group.entries, items),
            Entry::Item(item) => items.push(item),
            Entry::Label(_) | Entry::Separator(_) => {}
        }
    }
}

/// The text of the field of a closed combobox: the label of the item with the first value in
/// single mode, empty without one and in multiple mode.
fn closed_text(entries: &[ComboboxEntry], value: &[SharedString], multiple: bool) -> SharedString {
    let Some(first) = value.first().filter(|_| !multiple) else {
        return SharedString::default();
    };
    items(entries)
        .into_iter()
        .find(|item| item.value == *first)
        .map(|item| item.label.clone())
        .unwrap_or_default()
}

/// The text of the chip of `value`: the label of the item with that value, or the value.
fn chip_label(entries: &[ComboboxEntry], value: &SharedString) -> SharedString {
    items(entries)
        .into_iter()
        .find(|item| item.value == *value)
        .map(|item| item.label.clone())
        .unwrap_or_else(|| value.clone())
}

/// What a query shows: the document indexes of the shown items and groups, and whether no
/// item shows.
#[derive(Debug, Default, PartialEq, Eq)]
struct Shown {
    items: Vec<usize>,
    groups: Vec<usize>,
    empty: bool,
}

/// The items whose label matches `query`, and the groups that hold at least one of them.
fn shown(entries: &[ComboboxEntry], query: &str) -> Shown {
    let mut shown = Shown::default();
    let mut counters = (0, 0);
    collect_shown(entries, query, &mut shown, &mut counters);
    shown.empty = shown.items.is_empty();
    shown
}

/// Collects the shown items and groups of `entries`; `counters` holds the next item and
/// group index. Returns whether one of the items shows.
fn collect_shown(
    entries: &[ComboboxEntry],
    query: &str,
    shown: &mut Shown,
    counters: &mut (usize, usize),
) -> bool {
    let mut any = false;
    for ComboboxEntry(entry) in entries {
        match entry {
            Entry::Group(group) => {
                let ix = counters.1;
                counters.1 += 1;
                if collect_shown(&group.entries, query, shown, counters) {
                    shown.groups.push(ix);
                    any = true;
                }
            }
            Entry::Item(item) => {
                let ix = counters.0;
                counters.0 += 1;
                if matches(&item.label, query) {
                    shown.items.push(ix);
                    any = true;
                }
            }
            Entry::Label(_) | Entry::Separator(_) => {}
        }
    }
    any
}

/// The pixel width of a user style, when it sets one.
fn user_width(style: &StyleRefinement) -> Option<Pixels> {
    match style.size.width {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(width)))) => {
            Some(width)
        }
        _ => None,
    }
}

fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// What the parts of a combobox share while they render.
struct Shared {
    id: ElementId,
    state: Entity<ComboboxState>,
    value: Vec<SharedString>,
    multiple: bool,
    on_change: Option<Rc<ChangeHandler>>,
    theme: Theme,
}

impl Shared {
    fn input(&self, cx: &App) -> Entity<InputState> {
        self.state.read(cx).input.clone()
    }

    /// Reports `value` to the change handler, without the borrow of `self`.
    fn reporter(&self) -> impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static {
        let on_change = self.on_change.clone();
        move |value, window, cx| {
            if let Some(on_change) = &on_change {
                on_change(value, window, cx);
            }
        }
    }

    fn anchor(
        &self,
        anchor: Anchor,
        open: bool,
        label: SharedString,
        entries: &[ComboboxEntry],
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        match anchor {
            Anchor::Input(input) => self.input_group(input, open, false, cx).into_any_element(),
            Anchor::Chips(chips) => self.chips(chips, entries, window, cx).into_any_element(),
            Anchor::Trigger(trigger) => self.trigger(trigger, open, label).into_any_element(),
        }
    }

    /// The input group: the field on the combobox text, the user addons and an end addon
    /// with the chevron or the clear button. Inside the list it keeps its unfocused look.
    fn input_group(
        &self,
        input: ComboboxInput,
        open: bool,
        in_content: bool,
        cx: &App,
    ) -> InputGroup {
        let theme = &self.theme;
        let field = InputGroupInput::new()
            .id(child_id(&self.id, "input"))
            .state(&self.input(cx))
            .placeholder(input.placeholder.clone())
            .disabled(input.disabled)
            .invalid(input.invalid);
        let end = InputGroupAddon::new()
            .align(InputGroupAddonAlign::InlineEnd)
            .children(self.end_button(&input, open, cx));
        let mut group = InputGroup::new()
            .w(px(214.))
            .in_combobox_content(in_content)
            .child(field)
            .children(input.addons)
            .child(end)
            .when(in_content, |group| {
                group
                    .w_auto()
                    .m_1()
                    .mb_0()
                    .bg(theme.input.opacity(0.3))
                    .border_color(theme.input.opacity(0.3))
            });
        group.style().refine(&input.style);
        group
    }

    /// The clear button while it shows, or else the chevron when it shows.
    fn end_button(&self, input: &ComboboxInput, open: bool, cx: &App) -> Option<InputGroupButton> {
        if input.show_clear && !self.value.is_empty() {
            Some(self.clear_button(input.disabled, cx))
        } else if input.show_trigger {
            Some(self.chevron_button(input.disabled, open))
        } else {
            None
        }
    }

    /// `InputGroupButton size="icon-xs"` with a muted chevron: it opens and closes the list.
    fn chevron_button(&self, disabled: bool, open: bool) -> InputGroupButton {
        let state = self.state.clone();
        InputGroupButton::new()
            .id(child_id(&self.id, "chevron"))
            .size(InputGroupButtonSize::IconExtraSmall)
            .expanded(open)
            .disabled(disabled)
            .on_click(move |_, window, cx| send(&state, PopupEvent::TriggerClicked, window, cx))
            .child(chevron(&self.theme))
    }

    /// `InputGroupButton size="icon-xs"` with an X: it empties the value and the field.
    fn clear_button(&self, disabled: bool, cx: &App) -> InputGroupButton {
        let input = self.input(cx);
        let report = self.reporter();
        InputGroupButton::new()
            .id(child_id(&self.id, "clear"))
            .size(InputGroupButtonSize::IconExtraSmall)
            .disabled(disabled)
            .on_click(move |_, window, cx| {
                input.update(cx, |input, cx| input.set_text("", cx));
                report(Vec::new(), window, cx);
            })
            .child(Icon::new(IconName::X).text_color(self.theme.muted_foreground))
    }

    /// The bordered box with one chip per value and the text input, with the colors and the
    /// ring of an input.
    fn chips(
        &self,
        chips: ComboboxChips,
        entries: &[ComboboxEntry],
        window: &Window,
        cx: &App,
    ) -> Div {
        let theme = &self.theme;
        let input = self.input(cx);
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        let colors = input::colors(focused, chips.invalid, false, theme);
        let items: Vec<AnyElement> = self
            .value
            .iter()
            .enumerate()
            .map(|(ix, value)| self.chip(ix, chip_label(entries, value), &chips))
            .collect();
        let field = Input::new()
            .id(child_id(&self.id, "chips-input"))
            .state(&input)
            .placeholder(chips.placeholder.clone())
            .disabled(chips.disabled)
            .bare(true)
            .flex_1()
            .min_w(px(64.))
            .h(px(20.))
            .px_0()
            .py_0();
        let chips_box = chips_box(!items.is_empty(), colors.border, colors.background, theme)
            .children(items)
            .child(field)
            .when_some(colors.ring, |chips_box, ring| {
                chips_box.child(invalid_ring(ring, theme.radius_lg))
            });
        if chips.disabled {
            return chips_box;
        }
        self.backspace_removes_last_chip(chips_box, input)
    }

    /// Backspace in the empty text input reports the value without its last chip.
    fn backspace_removes_last_chip(&self, chips_box: Div, field: Entity<InputState>) -> Div {
        let mut rest = self.value.clone();
        let removed = rest.pop().is_some();
        let report = self.reporter();
        chips_box.capture_action(move |_: &input::Backspace, window, cx| {
            if removed && field.read(cx).text().is_empty() {
                report(rest.clone(), window, cx);
            }
        })
    }

    /// `bg-muted h-[21px] rounded-sm px-1.5 text-xs font-medium`, with the remove button.
    fn chip(&self, ix: usize, label: SharedString, chips: &ComboboxChips) -> AnyElement {
        let theme = &self.theme;
        let remove = chips
            .show_remove
            .then(|| self.chip_remove(ix, chips.disabled));
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_1()
            .h(px(21.))
            .px_1p5()
            .when(remove.is_some(), |chip| chip.pr_0())
            .rounded(theme.radius_sm)
            .bg(theme.muted)
            .text_color(theme.foreground)
            .text_size(theme.text_xs)
            .line_height(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when(chips.disabled, |chip| {
                chip.opacity(0.5).cursor_not_allowed()
            })
            .child(label)
            .children(remove)
            .into_any_element()
    }

    /// A ghost `icon-xs` button with a 12px X, at half opacity until hovered: it reports the
    /// value without the chip `ix`.
    fn chip_remove(&self, ix: usize, disabled: bool) -> Stateful<Div> {
        let mut rest = self.value.clone();
        rest.remove(ix);
        let report = self.reporter();
        div()
            .id(child_id(&self.id, format!("chip-remove-{ix}")))
            .ml(px(-4.))
            .opacity(0.5)
            .hover(|style| style.opacity(1.))
            .child(
                Button::new()
                    .id(child_id(&self.id, format!("chip-remove-button-{ix}")))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconExtraSmall)
                    .disabled(disabled)
                    .on_click(move |_, window, cx| {
                        window.prevent_default();
                        report(rest.clone(), window, cx);
                    })
                    .child(Icon::new(IconName::X).size_3()),
            )
    }

    /// An outline button with the label of the selected item and a muted chevron.
    fn trigger(&self, trigger: ComboboxTrigger, open: bool, label: SharedString) -> Button {
        let state = self.state.clone();
        let mut button = Button::new()
            .id(child_id(&self.id, "trigger"))
            .variant(ButtonVariant::Outline)
            .expanded(open)
            .justify_between()
            .font_weight(FontWeight::NORMAL)
            .on_click(move |_, window, cx| send(&state, PopupEvent::TriggerClicked, window, cx))
            .child(label)
            .child(chevron(&self.theme));
        button.style().refine(&trigger.style);
        button
    }

    /// The list panel below the anchor. Nothing until the anchor bounds are known.
    fn popup(
        &self,
        content: ComboboxContent,
        chips: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let Some(anchor) = self.state.read(cx).anchor_bounds.get() else {
            window.request_animation_frame();
            return None;
        };
        let viewport = window.viewport_size();
        let mut style = content.style;
        let width = content_width(anchor.size.width, chips, user_width(&style), viewport.width);
        style.size.width = None;
        let placed = placement(anchor, viewport, width, content.align_offset);
        let search = content
            .input
            .map(|input| self.input_group(input, true, true, cx));
        let list = self.list(content.entries, &placed, cx);
        let panel = self
            .panel(width, &placed, &style, anchor, cx)
            .children(search)
            .when(list.empty, |panel| {
                panel.child(empty_text(content.empty, &self.theme))
            })
            .child(list.element);
        Some(
            top_layer(
                anchored()
                    .position(placed.origin)
                    .snap_to_window_with_margin(px(5.))
                    .child(panel),
            )
            .with_priority(2)
            .into_any_element(),
        )
    }

    /// `bg-popover text-popover-foreground ring-1 ring-foreground/10 shadow-md rounded-lg`, with
    /// the keys of the list and closed by a mouse down outside it and its anchor.
    fn panel(
        &self,
        width: Pixels,
        placed: &Placement,
        style: &StyleRefinement,
        anchor: Bounds<Pixels>,
        cx: &App,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let handle = self.state.read(cx).handle.clone();
        let state = self.state.clone();
        let mut panel = div()
            .id(child_id(&self.id, "content"))
            .occlude()
            .flex()
            .flex_col()
            .w(width)
            .max_h(placed.max_height)
            .overflow_hidden()
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .rounded(theme.radius_lg)
            .shadow(list_shadow(theme));
        panel.style().refine(style);
        keyboard(panel, &self.state)
            .track_focus(&handle)
            .on_mouse_down_out(move |event, window, cx| {
                if !anchor.contains(&event.position) {
                    send(&state, PopupEvent::ClickedOutside, window, cx);
                }
            })
    }

    /// The scrolling list of the shown entries, and whether no item shows.
    fn list(&self, entries: Vec<ComboboxEntry>, placed: &Placement, cx: &mut App) -> ListElement {
        let query = self.state.read(cx).query(cx);
        let shown = shown(&entries, &query);
        let all = items(&entries);
        let enabled: Vec<bool> = shown.items.iter().map(|&ix| !all[ix].disabled).collect();
        self.state
            .update(cx, |state, _| state.settle_highlight(&enabled));
        let (highlighted, scroll, row_bounds) = {
            let state = self.state.read(cx);
            (
                state.highlighted,
                state.scroll.clone(),
                state.row_bounds.clone(),
            )
        };
        row_bounds.replace(vec![None; enabled.len()]);
        let empty = shown.empty;
        let mut rows = Rows {
            combobox: self,
            shown,
            highlighted,
            row_bounds,
            item_ix: 0,
            group_ix: 0,
            activations: Vec::new(),
        };
        let children = rows.entries(entries);
        let activations = rows.activations;
        self.state.update(cx, |state, _| state.rows = activations);
        let element = div()
            .id(child_id(&self.id, "list"))
            .flex()
            .flex_col()
            .p_1()
            .when(empty, |list| list.p_0())
            .max_h(placed.list_max_height)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(children);
        ListElement { element, empty }
    }

    /// Reports the value with `item` chosen, after closing or keeping the list open.
    fn choose(&self, item: SharedString) -> Activation {
        let state = self.state.clone();
        let next = chosen(&self.value, &item, self.multiple);
        let report = self.reporter();
        Rc::new(move |window, cx| {
            chose(&state, window, cx);
            report(next.clone(), window, cx);
        })
    }

    fn selected(&self, item: &SharedString) -> bool {
        if self.multiple {
            self.value.contains(item)
        } else {
            self.value.first() == Some(item)
        }
    }
}

/// The scrolling list and whether it shows no item.
struct ListElement {
    element: Stateful<Div>,
    empty: bool,
}

/// Walks the entries of the list and renders the shown ones.
struct Rows<'a> {
    combobox: &'a Shared,
    shown: Shown,
    highlighted: Option<usize>,
    row_bounds: Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>,
    item_ix: usize,
    group_ix: usize,
    /// What choosing each rendered row does; `None` for a disabled item.
    activations: Vec<Option<Activation>>,
}

impl Rows<'_> {
    fn entries(&mut self, entries: Vec<ComboboxEntry>) -> Vec<AnyElement> {
        entries
            .into_iter()
            .filter_map(|ComboboxEntry(entry)| self.entry(entry))
            .collect()
    }

    fn entry(&mut self, entry: Entry) -> Option<AnyElement> {
        let combobox = self.combobox;
        let theme = &combobox.theme;
        match entry {
            Entry::Group(group) => {
                let ix = self.group_ix;
                self.group_ix += 1;
                let rows = self.entries(group.entries);
                self.shown
                    .groups
                    .contains(&ix)
                    .then(|| div().flex().flex_col().children(rows).into_any_element())
            }
            Entry::Label(label) => Some(label_row(label.text, theme)),
            Entry::Item(item) => {
                let ix = self.item_ix;
                self.item_ix += 1;
                self.shown.items.contains(&ix).then(|| self.item(ix, item))
            }
            Entry::Separator(_) => Some(separator(theme)),
        }
    }

    fn item(&mut self, ix: usize, item: ComboboxItem) -> AnyElement {
        let row = self.activations.len();
        let activation = (!item.disabled).then(|| self.combobox.choose(item.value.clone()));
        self.activations.push(activation.clone());
        let highlighted = activation.is_some() && self.highlighted == Some(row);
        let selected = self.combobox.selected(&item.value);
        let content = item.content.unwrap_or_else(|| {
            div()
                .whitespace_nowrap()
                .child(item.label)
                .into_any_element()
        });
        let element = item_row(
            child_id(&self.combobox.id, format!("item-{ix}")),
            content,
            highlighted,
            selected,
            &self.combobox.theme,
        );
        let element = match activation {
            Some(activation) => self.interactive(element, row, activation),
            None => element.opacity(0.5).into_any_element(),
        };
        let bounds = self.row_bounds.clone();
        div()
            .on_children_prepainted(move |children, _, _| {
                if let Some(slot) = bounds.borrow_mut().get_mut(row) {
                    *slot = children.first().copied();
                }
            })
            .child(element)
            .into_any_element()
    }

    /// A row that highlights while hovered and runs `activation` on a click.
    fn interactive(&self, row: Stateful<Div>, ix: usize, activation: Activation) -> AnyElement {
        let state = self.combobox.state.clone();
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

/// The bordered box of a chips anchor: `min-h-8 px-2.5 py-1 gap-1 rounded-lg`, `px-1` with
/// chips.
fn chips_box(has_chips: bool, border: Hsla, background: Hsla, theme: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .w_full()
        .min_h(px(32.))
        .px_2p5()
        .when(has_chips, |chips_box| chips_box.px_1())
        .py_1()
        .border_1()
        .border_color(border)
        .bg(background)
        .rounded(theme.radius_lg)
        .text_size(theme.text_sm)
        .line_height(px(20.))
}

/// `text-muted-foreground size-4` chevron.
fn chevron(theme: &Theme) -> Icon {
    Icon::new(IconName::ChevronDown)
        .size_4()
        .flex_none()
        .text_color(theme.muted_foreground)
}

/// `text-muted-foreground w-full justify-center py-2 text-center text-sm`.
fn empty_text(text: SharedString, theme: &Theme) -> Div {
    div()
        .flex()
        .w_full()
        .justify_center()
        .py_2()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .text_color(theme.muted_foreground)
        .child(text)
}

/// `text-muted-foreground px-2 py-1.5 text-xs`.
fn label_row(text: SharedString, theme: &Theme) -> AnyElement {
    div()
        .px_2()
        .py_1p5()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .text_color(theme.muted_foreground)
        .whitespace_nowrap()
        .child(text)
        .into_any_element()
}

/// `bg-border -mx-1 my-1 h-px`.
fn separator(theme: &Theme) -> AnyElement {
    div()
        .h(px(1.))
        .mx(px(-4.))
        .my_1()
        .bg(theme.border)
        .into_any_element()
}

/// `gap-2 rounded-md py-1 pr-8 pl-1.5 text-sm`, with the accent colors when highlighted and
/// the check when selected.
fn item_row(
    id: ElementId,
    content: AnyElement,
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
        .gap_2()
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
        .child(content)
        .when(selected, |row| row.child(check_indicator()))
}

/// `absolute right-2 flex size-4 items-center justify-center` with a check.
fn check_indicator() -> Div {
    div()
        .absolute()
        .right_2()
        .top_0()
        .bottom_0()
        .w(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::Check))
}

#[cfg(test)]
mod tests {
    use gpui::Styled;

    use super::*;

    fn item(value: &'static str) -> ComboboxItem {
        ComboboxItem::new().value(value).child(value.to_uppercase())
    }

    #[test]
    fn setters_store_values() {
        let combobox = Combobox::new()
            .id("framework")
            .value(["a", "b"])
            .multiple(true)
            .auto_highlight(true)
            .on_change(|_, _, _| {})
            .input(ComboboxInput::new())
            .child(ComboboxContent::new());
        assert_eq!(combobox.id, ElementId::Name("framework".into()));
        assert_eq!(
            combobox.value,
            vec![SharedString::from("a"), SharedString::from("b")]
        );
        assert!(combobox.multiple);
        assert!(combobox.auto_highlight);
        assert!(combobox.on_change.is_some());
        assert!(matches!(combobox.anchor, Some(Anchor::Input(_))));
        assert!(combobox.content.is_some());
        assert!(matches!(
            Combobox::new()
                .input(ComboboxInput::new())
                .chips(ComboboxChips::new())
                .anchor,
            Some(Anchor::Chips(_))
        ));
        assert!(matches!(
            Combobox::new().trigger(ComboboxTrigger::new()).anchor,
            Some(Anchor::Trigger(_))
        ));

        let input = ComboboxInput::new()
            .placeholder("Select a framework")
            .show_trigger(false)
            .show_clear(true)
            .disabled(true)
            .invalid(true)
            .child(InputGroupAddon::new())
            .w_full();
        assert_eq!(input.placeholder, SharedString::from("Select a framework"));
        assert!(!input.show_trigger);
        assert!(input.show_clear);
        assert!(input.disabled);
        assert!(input.invalid);
        assert_eq!(input.addons.len(), 1);
        assert!(input.style.size.width.is_some());

        let chips = ComboboxChips::new()
            .placeholder("Add framework")
            .show_remove(false)
            .disabled(true)
            .invalid(true)
            .max_w(px(320.));
        assert_eq!(chips.placeholder, SharedString::from("Add framework"));
        assert!(!chips.show_remove);
        assert!(chips.disabled);
        assert!(chips.invalid);
        assert!(chips.style.max_size.width.is_some());

        assert!(
            ComboboxTrigger::new()
                .w(px(256.))
                .style
                .size
                .width
                .is_some()
        );

        let content = ComboboxContent::new()
            .empty("No items found.")
            .input(ComboboxInput::new())
            .align_offset(px(-28.))
            .child(ComboboxSeparator::new())
            .children([item("a"), item("b")])
            .w(px(240.));
        assert_eq!(content.empty, SharedString::from("No items found."));
        assert!(content.input.is_some());
        assert_eq!(content.align_offset, px(-28.));
        assert_eq!(content.entries.len(), 3);
        assert_eq!(user_width(&content.style), Some(px(240.)));

        let group = ComboboxGroup::new()
            .child(ComboboxLabel::new().child("Europe"))
            .children([item("a")]);
        assert_eq!(group.entries.len(), 2);
        assert_eq!(
            ComboboxLabel::new().child("Europe").text,
            SharedString::from("Europe")
        );

        let item = ComboboxItem::new()
            .value("argentina")
            .disabled(true)
            .content(div())
            .child("Argentina");
        assert_eq!(item.value, SharedString::from("argentina"));
        assert_eq!(item.label, SharedString::from("Argentina"));
        assert!(item.disabled);
        assert!(item.content.is_some());
    }

    #[test]
    fn defaults() {
        let combobox = Combobox::new();
        assert!(combobox.value.is_empty());
        assert!(!combobox.multiple);
        assert!(!combobox.auto_highlight);
        assert!(combobox.on_change.is_none());
        assert!(combobox.anchor.is_none());
        assert!(combobox.content.is_none());
        assert_ne!(Combobox::new().id, Combobox::default().id);

        let input = ComboboxInput::new();
        assert!(input.show_trigger);
        assert!(!input.show_clear);
        assert!(!input.disabled);
        assert!(!input.invalid);
        assert!(input.addons.is_empty());

        assert!(ComboboxChips::new().show_remove);

        let content = ComboboxContent::new();
        assert_eq!(content.align_offset, px(0.));
        assert_eq!(content.empty, SharedString::default());
        assert!(content.input.is_none());
        assert_eq!(user_width(&content.style), None);

        let item = ComboboxItem::new();
        assert_eq!(item.value, SharedString::default());
        assert!(!item.disabled);
        assert!(item.content.is_none());
    }

    #[test]
    fn filter_hides_groups_without_matches_and_reports_empty() {
        let entries: Vec<ComboboxEntry> = vec![
            ComboboxGroup::new()
                .child(ComboboxLabel::new().child("First"))
                .child(item("apple"))
                .child(item("banana"))
                .child(ComboboxSeparator::new())
                .into(),
            ComboboxGroup::new()
                .child(ComboboxLabel::new().child("Second"))
                .child(item("cherry"))
                .into(),
            item("plum").into(),
        ];
        assert_eq!(
            shown(&entries, ""),
            Shown {
                items: vec![0, 1, 2, 3],
                groups: vec![0, 1],
                empty: false,
            }
        );
        assert_eq!(
            shown(&entries, "An"),
            Shown {
                items: vec![1],
                groups: vec![0],
                empty: false,
            }
        );
        assert_eq!(
            shown(&entries, "ch"),
            Shown {
                items: vec![2],
                groups: vec![1],
                empty: false,
            }
        );
        assert_eq!(
            shown(&entries, "kiwi"),
            Shown {
                items: vec![],
                groups: vec![],
                empty: true,
            }
        );
    }

    #[test]
    fn closed_text_is_the_selected_label_in_single_mode() {
        let entries: Vec<ComboboxEntry> = vec![
            ComboboxGroup::new().child(item("a")).into(),
            item("b").into(),
        ];
        let value = |values: &[&'static str]| -> Vec<SharedString> {
            values.iter().map(|v| SharedString::from(*v)).collect()
        };
        assert_eq!(closed_text(&entries, &value(&["b"]), false), "B");
        assert_eq!(closed_text(&entries, &value(&["a", "b"]), false), "A");
        assert_eq!(closed_text(&entries, &value(&[]), false), "");
        assert_eq!(closed_text(&entries, &value(&["kiwi"]), false), "");
        assert_eq!(closed_text(&entries, &value(&["a"]), true), "");
    }

    #[test]
    fn chip_label_is_the_item_label_or_the_value() {
        let entries: Vec<ComboboxEntry> = vec![item("a").into()];
        assert_eq!(chip_label(&entries, &"a".into()), "A");
        assert_eq!(chip_label(&entries, &"kiwi".into()), "kiwi");
    }
}
