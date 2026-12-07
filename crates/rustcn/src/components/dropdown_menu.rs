//! shadcn `<DropdownMenu>`: a menu of actions or options that opens from a trigger button.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Corner, Div, ElementId, Entity, FocusHandle, FontWeight,
    Hsla, KeyBinding, MouseButton, Pixels, Point, SharedString, Size, Stateful, StyleRefinement,
    Window, anchored, black, div, point, prelude::*, px, transparent_black,
};

use crate::{
    icon::{Icon, IconName},
    overlay::top_layer,
    theme::{ActiveTheme, Theme, ThemeMode},
};

mod placement;
mod state;

use placement::placement;
pub(crate) use state::MenuState;
use state::{Activation, Highlight, NavEntry, SubBounds, sync_open};

gpui::actions!(
    dropdown_menu,
    [
        Close,
        SelectNext,
        SelectPrevious,
        Confirm,
        OpenSubmenu,
        CloseSubmenu
    ]
);

const KEY_CONTEXT: &str = "DropdownMenu";

/// Binds escape, down, up, enter, space, right and left in the key context "DropdownMenu", used
/// by [`DropdownMenu`], [`ContextMenu`](crate::ContextMenu) and [`Menubar`](crate::Menubar).
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", Close, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("enter", Confirm, context),
        KeyBinding::new("space", Confirm, context),
        KeyBinding::new("right", OpenSubmenu, context),
        KeyBinding::new("left", CloseSubmenu, context),
    ]);
}

/// The side of the trigger a [`DropdownMenuContent`] opens on.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownMenuSide {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

/// Which edges of a [`DropdownMenuContent`] and its trigger line up.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownMenuAlign {
    #[default]
    Start,
    End,
}

/// Visual style of a [`DropdownMenuItem`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}

pub(crate) type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type CheckedHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type RightClick = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;
type ValueHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A menu that opens from a trigger. It is controlled: keep `open` in your view and set it
/// in `on_open_change`. While open it blocks the page; a click outside, Escape or a selected item
/// reports `false`. Its id defaults to the call site of [`DropdownMenu::new`].
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    trigger: Option<AnyElement>,
    content: Option<DropdownMenuContent>,
}

/// The panel of a [`DropdownMenu`]: its entries, and where it opens.
pub struct DropdownMenuContent {
    side: DropdownMenuSide,
    align: DropdownMenuAlign,
    side_offset: Pixels,
    align_offset: Pixels,
    style: StyleRefinement,
    entries: Vec<DropdownMenuEntry>,
}

/// Anything a menu holds. Every part of a menu converts into it.
pub struct DropdownMenuEntry(Entry);

enum Entry {
    Group(DropdownMenuGroup),
    Label(DropdownMenuLabel),
    Item(DropdownMenuItem),
    CheckboxItem(DropdownMenuCheckboxItem),
    RadioGroup(DropdownMenuRadioGroup),
    Separator(DropdownMenuSeparator),
    Sub(DropdownMenuSub),
}

/// Entries that belong together. A group adds no space.
#[derive(Default)]
pub struct DropdownMenuGroup {
    entries: Vec<DropdownMenuEntry>,
}

/// A muted heading. It is not highlighted and not clickable.
#[derive(Default)]
pub struct DropdownMenuLabel {
    inset: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// An action. A click or Enter calls `on_select`, then closes the menu.
pub struct DropdownMenuItem {
    id: ElementId,
    variant: DropdownMenuItemVariant,
    inset: bool,
    disabled: bool,
    shortcut: Option<SharedString>,
    on_select: Option<SelectHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A toggle with a check at its right. A click reports the opposite value; the menu stays open.
pub struct DropdownMenuCheckboxItem {
    id: ElementId,
    checked: bool,
    on_change: Option<CheckedHandler>,
    inset: bool,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// Exclusive choices: the [`DropdownMenuRadioItem`] whose value is `value` shows a check.
#[derive(Default)]
pub struct DropdownMenuRadioGroup {
    value: SharedString,
    on_change: Option<ValueHandler>,
    items: Vec<DropdownMenuRadioItem>,
}

/// One choice of a [`DropdownMenuRadioGroup`].
pub struct DropdownMenuRadioItem {
    id: ElementId,
    value: SharedString,
    inset: bool,
    disabled: bool,
    close_on_click: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 1px line between entries.
#[derive(Default)]
pub struct DropdownMenuSeparator {
    style: StyleRefinement,
}

/// A nested menu: its trigger opens a panel with its entries at its right. Its style applies to
/// that panel. A sub without a trigger is not shown.
#[derive(Default)]
pub struct DropdownMenuSub {
    trigger: Option<DropdownMenuSubTrigger>,
    style: Box<StyleRefinement>,
    entries: Vec<DropdownMenuEntry>,
}

/// The entry that opens a [`DropdownMenuSub`], with a chevron at its right.
pub struct DropdownMenuSubTrigger {
    id: ElementId,
    inset: bool,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    DropdownMenuContent,
    DropdownMenuLabel,
    DropdownMenuItem,
    DropdownMenuCheckboxItem,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuSub,
    DropdownMenuSubTrigger,
);
impl_parent_element!(
    DropdownMenuLabel,
    DropdownMenuItem,
    DropdownMenuCheckboxItem,
    DropdownMenuRadioItem,
    DropdownMenuSubTrigger,
);

/// Implements `From<part>` for [`DropdownMenuEntry`].
macro_rules! entries {
    ($($part:ident => $variant:ident),* $(,)?) => {$(
        impl From<$part> for DropdownMenuEntry {
            fn from(part: $part) -> Self {
                Self(Entry::$variant(part))
            }
        }
    )*};
}

entries!(
    DropdownMenuGroup => Group,
    DropdownMenuLabel => Label,
    DropdownMenuItem => Item,
    DropdownMenuCheckboxItem => CheckboxItem,
    DropdownMenuRadioGroup => RadioGroup,
    DropdownMenuSeparator => Separator,
    DropdownMenuSub => Sub,
);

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

track_caller_default!(
    DropdownMenu,
    DropdownMenuItem,
    DropdownMenuCheckboxItem,
    DropdownMenuRadioItem,
    DropdownMenuSubTrigger,
);

impl DropdownMenu {
    /// Creates a closed menu identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            on_open_change: None,
            trigger: None,
            content: None,
        }
    }

    /// Overrides the element id, which keys the menu state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the menu.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called with `true` when the trigger is clicked and with `false` when
    /// the menu closes. Store the value and pass it to [`DropdownMenu::open`].
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the element that opens the menu. It must not handle clicks itself.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets the content. A menu has one content: a second call replaces the first.
    pub fn child(mut self, content: DropdownMenuContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl DropdownMenuContent {
    /// Creates an empty panel that opens below its trigger, start-aligned, 4px away.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the side of the trigger the panel opens on.
    pub fn side(mut self, side: DropdownMenuSide) -> Self {
        self.side = side;
        self
    }

    /// Sets which edges of the panel and the trigger line up.
    pub fn align(mut self, align: DropdownMenuAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the distance between the panel and the trigger.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// Moves the panel along the edge of the trigger.
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    /// Adds an entry.
    pub fn child(mut self, entry: impl Into<DropdownMenuEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds entries.
    pub fn children(
        mut self,
        entries: impl IntoIterator<Item = impl Into<DropdownMenuEntry>>,
    ) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl Default for DropdownMenuContent {
    fn default() -> Self {
        Self {
            side: DropdownMenuSide::default(),
            align: DropdownMenuAlign::default(),
            side_offset: px(4.),
            align_offset: px(0.),
            style: StyleRefinement::default(),
            entries: Vec::new(),
        }
    }
}

impl DropdownMenuGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an entry.
    pub fn child(mut self, entry: impl Into<DropdownMenuEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds entries.
    pub fn children(
        mut self,
        entries: impl IntoIterator<Item = impl Into<DropdownMenuEntry>>,
    ) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl DropdownMenuLabel {
    /// Creates an empty label.
    pub fn new() -> Self {
        Self::default()
    }

    /// Indents the label 28px, to line up with entries that have an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Renders the label in extra-small text, or in small text when `text_sm` is set.
    fn render(self, theme: &Theme, text_sm: bool) -> AnyElement {
        let (text_size, line_height) = if text_sm {
            (theme.text_sm, px(20.))
        } else {
            (theme.text_xs, px(16.))
        };
        let mut label = div()
            .px_1p5()
            .py_1()
            .text_size(text_size)
            .line_height(line_height)
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.muted_foreground)
            .when(self.inset, |label| label.pl(px(28.)));
        label.style().refine(&self.style);
        label.children(self.children).into_any_element()
    }
}

impl DropdownMenuItem {
    /// Creates an item identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: DropdownMenuItemVariant::default(),
            inset: false,
            disabled: false,
            shortcut: None,
            on_select: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: DropdownMenuItemVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Indents the item 28px, to line up with entries that have an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Disables the item: dimmed, never highlighted, no click or keyboard handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a keyboard hint at the right end of the item.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Sets the handler called by a click or Enter, before the menu closes.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl DropdownMenuCheckboxItem {
    /// Creates an unchecked item identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            checked: false,
            on_change: None,
            inset: false,
            disabled: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows the check.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the handler called with the new checked value on a click or Enter.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Indents the item 28px, to line up with entries that have an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Disables the item: dimmed, never highlighted, no click or keyboard handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl DropdownMenuRadioGroup {
    /// Creates an empty group with no selected value.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value of the selected item.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the handler called with the value of an item that is clicked while not selected.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: DropdownMenuRadioItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = DropdownMenuRadioItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl DropdownMenuRadioItem {
    /// Creates an item with an empty value, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: SharedString::default(),
            inset: false,
            disabled: false,
            close_on_click: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the value that identifies the item in its group.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Indents the item 28px, to line up with entries that have an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Disables the item: dimmed, never highlighted, no click or keyboard handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Closes the menu after a click or Enter on the item, also when it is already selected.
    pub fn close_on_click(mut self, close: bool) -> Self {
        self.close_on_click = close;
        self
    }
}

impl DropdownMenuSeparator {
    /// Creates a separator.
    pub fn new() -> Self {
        Self::default()
    }

    fn render(self, theme: &Theme) -> AnyElement {
        let mut separator = div().mx(px(-4.)).my_1().h(px(1.)).bg(theme.border);
        separator.style().refine(&self.style);
        separator.into_any_element()
    }
}

impl DropdownMenuSub {
    /// Creates a submenu without a trigger and entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the entry that opens the submenu.
    pub fn trigger(mut self, trigger: DropdownMenuSubTrigger) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Adds an entry.
    pub fn child(mut self, entry: impl Into<DropdownMenuEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds entries.
    pub fn children(
        mut self,
        entries: impl IntoIterator<Item = impl Into<DropdownMenuEntry>>,
    ) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }
}

impl DropdownMenuSubTrigger {
    /// Creates a sub trigger identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            inset: false,
            disabled: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Indents the sub trigger 28px, to line up with entries that have an icon.
    pub fn inset(mut self, inset: bool) -> Self {
        self.inset = inset;
        self
    }

    /// Disables the sub trigger: dimmed, never highlighted, its submenu never opens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_menu_state(&self.id, self.open, window, cx);
        let panels = self.content.filter(|_| self.open).map(|content| {
            let layout = panel_layout(state.read(cx).trigger_bounds.get());
            let on_open_change = self.on_open_change.clone();
            overlay(
                &self.id,
                &state,
                on_open_change,
                content,
                layout,
                window,
                cx,
            )
        });
        trigger(&self.id, self.trigger, &state, self.on_open_change, cx).children(panels)
    }
}

/// Where the root panel opens and how wide the panels are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PanelLayout {
    /// The bounds the root panel opens against; None until they are known.
    pub(crate) anchor: Option<Bounds<Pixels>>,
    /// Makes the root panel as wide as the anchor (`w-(--anchor-width)`).
    pub(crate) match_anchor_width: bool,
    pub(crate) root_min_width: Pixels,
    pub(crate) sub_min_width: Pixels,
    pub(crate) sub_align_offset: Pixels,
    /// Puts the check of checkbox and radio items at their start instead of their end.
    pub(crate) check_at_start: bool,
    /// Shows labels in small text instead of extra-small text.
    pub(crate) label_text_sm: bool,
    /// Moves the open menu to the pointer on a right mouse down on the trigger, instead of
    /// closing it.
    pub(crate) reopen_on_right_click: bool,
}

/// The keyed state of the menu `id`, synced with `open` (see [`sync_open`]).
pub(crate) fn use_menu_state(
    id: &ElementId,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<MenuState> {
    let state = window.use_keyed_state(id.clone(), cx, |_, cx| MenuState::new(cx));
    sync_open(&state, open, window, cx);
    state
}

/// The transparent layer with the root panel and the open sub panels of an open menu.
pub(crate) fn overlay(
    id: &ElementId,
    state: &Entity<MenuState>,
    on_open_change: Option<OpenChangeHandler>,
    content: DropdownMenuContent,
    layout: PanelLayout,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let close = close_handler(on_open_change);
    Overlay::new(id, state, close, layout, window, cx).render(content, window, cx)
}

/// Trigger width, 128px root minimum, 96px sub minimum, -3px sub offset.
fn panel_layout(anchor: Option<Bounds<Pixels>>) -> PanelLayout {
    PanelLayout {
        anchor,
        match_anchor_width: true,
        root_min_width: px(128.),
        sub_min_width: px(96.),
        sub_align_offset: px(-3.),
        check_at_start: false,
        label_text_sm: false,
        reopen_on_right_click: false,
    }
}

/// The handler that reports `false` to `on_open_change`.
fn close_handler(on_open_change: Option<OpenChangeHandler>) -> Activation {
    Rc::new(move |window, cx| {
        if let Some(handler) = &on_open_change {
            handler(false, window, cx);
        }
    })
}

/// The clickable wrapper of the trigger. It reports `true` on a click and stores the trigger
/// bounds that the panel opens against.
fn trigger(
    id: &ElementId,
    trigger: Option<AnyElement>,
    state: &Entity<MenuState>,
    on_open_change: Option<OpenChangeHandler>,
    cx: &App,
) -> Stateful<Div> {
    let bounds = state.read(cx).trigger_bounds.clone();
    div()
        .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
        .id(child_id(id, "trigger"))
        .flex()
        .when_some(on_open_change, |wrapper, handler| {
            wrapper.on_click(move |_, window, cx| handler(true, window, cx))
        })
        .children(trigger)
}

fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// What the panels of an open menu share while they render.
struct Overlay {
    id: ElementId,
    state: Entity<MenuState>,
    sub_bounds: SubBounds,
    close: Activation,
    highlight: Highlight,
    layout: PanelLayout,
    viewport: Size<Pixels>,
    theme: Theme,
}

/// What one menu level gives to the keyboard and to the next level.
#[derive(Default)]
struct Level {
    nav: Vec<NavEntry>,
    open_sub: Option<(Vec<DropdownMenuEntry>, StyleRefinement)>,
}

impl Overlay {
    fn new(
        id: &ElementId,
        state: &Entity<MenuState>,
        close: Activation,
        layout: PanelLayout,
        window: &Window,
        cx: &App,
    ) -> Self {
        Self {
            id: id.clone(),
            state: state.clone(),
            sub_bounds: state.read(cx).sub_bounds.clone(),
            close,
            highlight: state.read(cx).highlight.clone(),
            layout,
            viewport: window.viewport_size(),
            theme: cx.theme().clone(),
        }
    }

    /// The transparent layer over the window with the root panel and the open sub panels.
    fn render(self, content: DropdownMenuContent, window: &mut Window, cx: &mut App) -> AnyElement {
        let (panels, nav) = self.panels(content, cx);
        if panels.len() < nav.len().max(1) {
            window.request_animation_frame();
        }
        self.state.update(cx, |state, _| state.nav = nav);
        let right = self.right_click_handler();
        let layer = layer(self.viewport, self.close.clone(), right).children(panels);
        top_layer(anchored().position(point(px(0.), px(0.))).child(layer))
            .with_priority(1)
            .into_any_element()
    }

    /// What a right mouse down outside the panels does: it moves a menu that reopens on a
    /// right click to the pointer when the pointer is on the trigger, and closes the menu
    /// otherwise.
    fn right_click_handler(&self) -> RightClick {
        let (state, close) = (self.state.clone(), self.close.clone());
        let reopen = self.layout.reopen_on_right_click;
        Rc::new(move |position, window, cx| {
            if reopen && state.read(cx).on_trigger(position) {
                state.update(cx, |state, cx| {
                    state.reopen_at(position);
                    cx.notify();
                });
            } else {
                close(window, cx);
            }
        })
    }

    fn panels(
        &self,
        content: DropdownMenuContent,
        cx: &App,
    ) -> (Vec<AnyElement>, Vec<Vec<NavEntry>>) {
        let state = self.state.read(cx);
        let Some(anchor) = self.layout.anchor else {
            return (Vec::new(), Vec::new());
        };
        let (root, level) = self.root_panel(content, anchor, &state.handle);
        let sub_bounds = self.sub_bounds.borrow().clone();
        let mut panels = vec![root];
        let mut nav = vec![level.nav];
        let mut open_sub = level.open_sub;
        while let Some((entries, style)) = open_sub.take() {
            let parent = &self.highlight.path[..nav.len()];
            let (elements, level) = self.level(parent, entries);
            if let Some(bounds) = sub_bounds.get(parent) {
                panels.push(self.sub_panel(nav.len(), *bounds, &style, elements));
            }
            nav.push(level.nav);
            open_sub = level.open_sub;
        }
        (panels, nav)
    }

    /// The panel next to the anchor, sized by the layout, with the user style.
    fn root_panel(
        &self,
        content: DropdownMenuContent,
        anchor: Bounds<Pixels>,
        handle: &FocusHandle,
    ) -> (AnyElement, Level) {
        let DropdownMenuContent {
            side,
            align,
            side_offset,
            align_offset,
            style,
            entries,
        } = content;
        let (elements, level) = self.level(&[], entries);
        let (corner, position) = placement(anchor, side, align, side_offset, align_offset);
        let layout = self.layout;
        let mut panel = self
            .panel(0, root_shadow(&self.theme))
            .when(layout.match_anchor_width, |panel| {
                panel.w(anchor.size.width)
            })
            .min_w(layout.root_min_width);
        panel.style().refine(&style);
        let root = self.keyboard(panel, handle).children(elements);
        (anchor_at(corner, position, root), level)
    }

    /// A panel of level `depth`: popover colors, a ring, rounded corners and 4px padding.
    fn panel(&self, depth: usize, shadow: Vec<BoxShadow>) -> Stateful<Div> {
        let theme = &self.theme;
        div()
            .id(child_id(&self.id, format!("panel-{depth}")))
            .flex()
            .flex_col()
            .p_1()
            .rounded(theme.radius_lg)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .shadow(shadow)
            .max_h(self.viewport.height - px(10.))
            .overflow_y_scroll()
            .occlude()
    }

    fn sub_panel(
        &self,
        depth: usize,
        trigger: Bounds<Pixels>,
        style: &StyleRefinement,
        elements: Vec<AnyElement>,
    ) -> AnyElement {
        let (corner, position) = placement(
            trigger,
            DropdownMenuSide::Right,
            DropdownMenuAlign::Start,
            px(0.),
            self.layout.sub_align_offset,
        );
        let mut panel = self
            .panel(depth, sub_shadow(&self.theme))
            .min_w(self.layout.sub_min_width);
        panel.style().refine(style);
        anchor_at(corner, position, panel.children(elements))
    }

    /// The key context, focus and keyboard actions of the root panel.
    fn keyboard(&self, panel: Stateful<Div>, handle: &FocusHandle) -> Stateful<Div> {
        let close = self.close.clone();
        let (next, previous, confirm, open, leave) = (
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
            self.state.clone(),
        );
        panel
            .key_context(KEY_CONTEXT)
            .track_focus(handle)
            .on_action(move |_: &Close, window, cx| close(window, cx))
            .on_action(move |_: &SelectNext, _, cx| step(&next, true, cx))
            .on_action(move |_: &SelectPrevious, _, cx| step(&previous, false, cx))
            .on_action(move |_: &Confirm, window, cx| {
                if let Some(activate) = confirm.read(cx).confirm() {
                    activate(window, cx);
                }
            })
            .on_action(move |_: &OpenSubmenu, _, cx| {
                let opened = open.update(cx, |state, cx| {
                    cx.notify();
                    state.open_submenu()
                });
                if !opened {
                    cx.propagate();
                }
            })
            .on_action(move |_: &CloseSubmenu, _, cx| {
                let left = leave.update(cx, |state, cx| {
                    cx.notify();
                    state.highlight.leave_submenu()
                });
                if !left {
                    cx.propagate();
                }
            })
    }
}

impl Overlay {
    /// Renders the entries of the level below `parent` and collects its navigation table.
    fn level(&self, parent: &[usize], entries: Vec<DropdownMenuEntry>) -> (Vec<AnyElement>, Level) {
        let mut level = Level::default();
        let elements = self.entries(parent, entries, &mut level);
        (elements, level)
    }

    fn entries(
        &self,
        parent: &[usize],
        entries: Vec<DropdownMenuEntry>,
        level: &mut Level,
    ) -> Vec<AnyElement> {
        entries
            .into_iter()
            .filter_map(|DropdownMenuEntry(entry)| self.entry(parent, entry, level))
            .collect()
    }

    fn entry(&self, parent: &[usize], entry: Entry, level: &mut Level) -> Option<AnyElement> {
        Some(match entry {
            Entry::Group(group) => div()
                .flex()
                .flex_col()
                .children(self.entries(parent, group.entries, level))
                .into_any_element(),
            Entry::Label(label) => label.render(&self.theme, self.layout.label_text_sm),
            Entry::Item(item) => self.item(parent, item, level),
            Entry::CheckboxItem(item) => self.checkbox_item(parent, item, level),
            Entry::RadioGroup(group) => self.radio_group(parent, group, level),
            Entry::Separator(separator) => separator.render(&self.theme),
            Entry::Sub(sub) => self.sub(parent, sub, level)?,
        })
    }

    /// The path of the next navigable entry of the level below `parent`, and whether it is
    /// highlighted.
    fn next_path(&self, parent: &[usize], level: &Level) -> (Vec<usize>, bool) {
        let ix = level.nav.len();
        let highlighted = self.highlight.path.get(parent.len()) == Some(&ix);
        let path = parent.iter().copied().chain([ix]).collect();
        (path, highlighted)
    }

    fn item(&self, parent: &[usize], item: DropdownMenuItem, level: &mut Level) -> AnyElement {
        let (path, highlighted) = self.next_path(parent, level);
        let highlighted = highlighted && !item.disabled;
        let colors = item_colors(item.variant, highlighted, &self.theme);
        let activate = select(item.on_select, self.close.clone());
        level.nav.push(NavEntry {
            enabled: !item.disabled,
            activate: activate.clone(),
            submenu: None,
        });
        let mut row = row(item.id, &colors, &self.theme)
            .px_1p5()
            .when(item.inset, |row| row.pl(px(28.)));
        row.style().refine(&item.style);
        let row = row.children(item.children).children(
            item.shortcut
                .map(|shortcut| self.shortcut(shortcut, highlighted)),
        );
        self.interactive(row, path, item.disabled, false, activate)
    }

    fn checkbox_item(
        &self,
        parent: &[usize],
        item: DropdownMenuCheckboxItem,
        level: &mut Level,
    ) -> AnyElement {
        let (path, highlighted) = self.next_path(parent, level);
        let checked = item.checked;
        let activate: Activation = Rc::new(move |window, cx| {
            if let Some(handler) = &item.on_change {
                handler(!checked, window, cx);
            }
        });
        level.nav.push(NavEntry {
            enabled: !item.disabled,
            activate: activate.clone(),
            submenu: None,
        });
        let row = self.choice(
            item.id,
            highlighted && !item.disabled,
            checked,
            item.inset,
            &item.style,
            item.children,
        );
        self.interactive(row, path, item.disabled, false, activate)
    }

    fn radio_group(
        &self,
        parent: &[usize],
        group: DropdownMenuRadioGroup,
        level: &mut Level,
    ) -> AnyElement {
        let DropdownMenuRadioGroup {
            value,
            on_change,
            items,
        } = group;
        let items: Vec<AnyElement> = items
            .into_iter()
            .map(|item| self.radio_item(parent, item, &value, on_change.clone(), level))
            .collect();
        div().flex().flex_col().children(items).into_any_element()
    }

    fn radio_item(
        &self,
        parent: &[usize],
        item: DropdownMenuRadioItem,
        selected: &SharedString,
        on_change: Option<ValueHandler>,
        level: &mut Level,
    ) -> AnyElement {
        let (path, highlighted) = self.next_path(parent, level);
        let checked = item.value == *selected;
        let close = item.close_on_click.then(|| self.close.clone());
        let activate = choose(item.value.clone(), checked, on_change, close);
        level.nav.push(NavEntry {
            enabled: !item.disabled,
            activate: activate.clone(),
            submenu: None,
        });
        let row = self.choice(
            item.id,
            highlighted && !item.disabled,
            checked,
            item.inset,
            &item.style,
            item.children,
        );
        self.interactive(row, path, item.disabled, false, activate)
    }

    /// The row of a checkbox or radio item: room for the check at its end, or at its start when
    /// the layout says so.
    fn choice(
        &self,
        id: ElementId,
        highlighted: bool,
        checked: bool,
        inset: bool,
        style: &StyleRefinement,
        children: Vec<AnyElement>,
    ) -> Stateful<Div> {
        let colors = item_colors(DropdownMenuItemVariant::Default, highlighted, &self.theme);
        let at_start = self.layout.check_at_start;
        let mut row = row(id, &colors, &self.theme)
            .map(|row| {
                if at_start {
                    row.pl(px(28.)).pr_1p5()
                } else {
                    row.pl_1p5().pr_8()
                }
            })
            .when(inset, |row| row.pl(px(28.)));
        row.style().refine(style);
        row.children(checked.then(|| indicator(at_start)))
            .children(children)
    }

    fn sub(&self, parent: &[usize], sub: DropdownMenuSub, level: &mut Level) -> Option<AnyElement> {
        let trigger = sub.trigger?;
        let (path, highlighted) = self.next_path(parent, level);
        let highlighted = highlighted && !trigger.disabled;
        let submenu = enabled_entries(&sub.entries);
        let activate = self.enter_submenu(submenu.clone());
        level.nav.push(NavEntry {
            enabled: !trigger.disabled,
            activate,
            submenu: Some(submenu),
        });
        if highlighted && self.highlight.open > parent.len() {
            level.open_sub = Some((sub.entries, *sub.style));
        }
        let colors = item_colors(DropdownMenuItemVariant::Default, highlighted, &self.theme);
        let mut row = row(trigger.id, &colors, &self.theme)
            .px_1p5()
            .when(trigger.inset, |row| row.pl(px(28.)));
        row.style().refine(&trigger.style);
        let row = row
            .children(trigger.children)
            .child(trailing().child(Icon::new(IconName::ChevronRight)));
        let open = self.open_submenu(path.clone());
        let row = self.interactive(row, path.clone(), trigger.disabled, true, open);
        let bounds = self.sub_bounds.clone();
        Some(
            div()
                .flex()
                .flex_col()
                .on_children_prepainted(move |children, _, _| {
                    if let Some(row) = children.first() {
                        bounds.borrow_mut().insert(path.clone(), *row);
                    }
                })
                .child(row)
                .into_any_element(),
        )
    }

    /// What Enter on a sub trigger does: open its submenu and highlight its first entry.
    fn enter_submenu(&self, submenu: Vec<bool>) -> Activation {
        let state = self.state.clone();
        Rc::new(move |_, cx| {
            state.update(cx, |state, cx| {
                state.highlight.enter_submenu(&submenu);
                cx.notify();
            })
        })
    }

    /// What a click on a sub trigger does: open its submenu.
    fn open_submenu(&self, path: Vec<usize>) -> Activation {
        let state = self.state.clone();
        Rc::new(move |_, cx| {
            state.update(cx, |state, cx| {
                state.highlight.hover(&path, true);
                cx.notify();
            })
        })
    }

    /// A row that highlights while hovered and runs `activate` on a click, or a dimmed row.
    fn interactive(
        &self,
        row: Stateful<Div>,
        path: Vec<usize>,
        disabled: bool,
        sub_trigger: bool,
        activate: Activation,
    ) -> AnyElement {
        if disabled {
            return row.opacity(0.5).into_any_element();
        }
        let state = self.state.clone();
        row.on_hover(move |hovered, _, cx| {
            state.update(cx, |state, cx| {
                if *hovered {
                    state.highlight.hover(&path, sub_trigger);
                } else {
                    state.highlight.unhover(&path);
                }
                cx.notify();
            })
        })
        .on_click(move |_, window, cx| activate(window, cx))
        .into_any_element()
    }

    fn shortcut(&self, shortcut: SharedString, highlighted: bool) -> Div {
        trailing()
            .text_size(self.theme.text_xs)
            .text_color(shortcut_color(highlighted, &self.theme))
            .child(shortcut)
    }
}

/// What a click on an item does: `on_select`, then close the menu.
fn select(on_select: Option<SelectHandler>, close: Activation) -> Activation {
    Rc::new(move |window, cx| {
        if let Some(handler) = &on_select {
            handler(window, cx);
        }
        close(window, cx);
    })
}

/// What a click on a radio item does: `on_change` unless it is already checked, then close the
/// menu when `close` is given.
fn choose(
    value: SharedString,
    checked: bool,
    on_change: Option<ValueHandler>,
    close: Option<Activation>,
) -> Activation {
    Rc::new(move |window, cx| {
        if let Some(handler) = on_change.as_ref().filter(|_| !checked) {
            handler(value.clone(), window, cx);
        }
        if let Some(close) = &close {
            close(window, cx);
        }
    })
}

/// Which navigable entries of a menu level are enabled, through groups and radio groups.
fn enabled_entries(entries: &[DropdownMenuEntry]) -> Vec<bool> {
    let mut enabled = Vec::new();
    collect_enabled(entries, &mut enabled);
    enabled
}

fn collect_enabled(entries: &[DropdownMenuEntry], enabled: &mut Vec<bool>) {
    for DropdownMenuEntry(entry) in entries {
        match entry {
            Entry::Group(group) => collect_enabled(&group.entries, enabled),
            Entry::Item(item) => enabled.push(!item.disabled),
            Entry::CheckboxItem(item) => enabled.push(!item.disabled),
            Entry::RadioGroup(group) => {
                enabled.extend(group.items.iter().map(|item| !item.disabled))
            }
            Entry::Sub(sub) => {
                enabled.extend(sub.trigger.as_ref().map(|trigger| !trigger.disabled))
            }
            Entry::Label(_) | Entry::Separator(_) => {}
        }
    }
}

fn step(state: &Entity<MenuState>, forward: bool, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.step(forward);
        cx.notify();
    })
}

/// The transparent layer over the whole window: it blocks the page, closes the menu on a left
/// mouse down outside the panels and hands a right mouse down to `right`.
fn layer(viewport: Size<Pixels>, close: Activation, right: RightClick) -> Div {
    div()
        .w(viewport.width)
        .h(viewport.height)
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| close(window, cx))
        .on_mouse_down(MouseButton::Right, move |event, window, cx| {
            right(event.position, window, cx)
        })
}

fn anchor_at(corner: Corner, position: Point<Pixels>, panel: impl IntoElement) -> AnyElement {
    anchored()
        .anchor(corner)
        .position(position)
        .snap_to_window_with_margin(px(5.))
        .child(panel)
        .into_any_element()
}

fn ring(theme: &Theme) -> BoxShadow {
    BoxShadow {
        color: theme.foreground.opacity(0.1),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
    }
}

fn drop_shadow(y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color: black().opacity(0.1),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
    }
}

/// `ring-1 shadow-md`.
fn root_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        ring(theme),
        drop_shadow(4., 6., -1.),
        drop_shadow(2., 4., -2.),
    ]
}

/// `ring-1 shadow-lg`.
fn sub_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        ring(theme),
        drop_shadow(10., 15., -3.),
        drop_shadow(4., 6., -4.),
    ]
}

/// Colors of an entry row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ItemColors {
    background: Hsla,
    foreground: Hsla,
}

/// The colors of an item of `variant`, highlighted or not.
fn item_colors(variant: DropdownMenuItemVariant, highlighted: bool, theme: &Theme) -> ItemColors {
    let (background, foreground) = match (variant, highlighted) {
        (DropdownMenuItemVariant::Default, false) => {
            (transparent_black(), theme.popover_foreground)
        }
        (DropdownMenuItemVariant::Default, true) => (theme.accent, theme.accent_foreground),
        (DropdownMenuItemVariant::Destructive, false) => (transparent_black(), theme.destructive),
        (DropdownMenuItemVariant::Destructive, true) => {
            let tint = if theme.mode() == ThemeMode::Dark {
                0.2
            } else {
                0.1
            };
            (theme.destructive.opacity(tint), theme.destructive)
        }
    };
    ItemColors {
        background,
        foreground,
    }
}

/// The color of a shortcut: muted, accent foreground while its item is highlighted.
fn shortcut_color(highlighted: bool, theme: &Theme) -> Hsla {
    if highlighted {
        theme.accent_foreground
    } else {
        theme.muted_foreground
    }
}

/// The base of every entry row: 28px high, small text, 6px gap.
fn row(id: ElementId, colors: &ItemColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .gap_1p5()
        .rounded(theme.radius_md)
        .py_1()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .cursor_default()
        .bg(colors.background)
        .text_color(colors.foreground)
}

/// The box of an element at the end of a row, like `ml-auto`: it takes the free space and
/// puts its content at its right. An auto margin would lose the gap before the element.
fn trailing() -> Div {
    div().flex_grow().flex().justify_end()
}

/// The check of a checked checkbox item or selected radio item: at its right, or in a 16px box
/// 6px from its left when `at_start` is set.
fn indicator(at_start: bool) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .map(|check| {
            if at_start {
                check.left_1p5().w(px(16.))
            } else {
                check.right_2()
            }
        })
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::Check))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let menu = DropdownMenu::new()
            .id("menu")
            .open(true)
            .on_open_change(|_, _, _| {})
            .trigger("Open")
            .child(DropdownMenuContent::new());
        assert_eq!(menu.id, ElementId::Name("menu".into()));
        assert!(menu.open);
        assert!(menu.on_open_change.is_some());
        assert!(menu.trigger.is_some());
        assert!(menu.content.is_some());

        let content = DropdownMenuContent::new()
            .side(DropdownMenuSide::Top)
            .align(DropdownMenuAlign::End)
            .side_offset(px(8.))
            .align_offset(px(2.))
            .child(DropdownMenuSeparator::new())
            .children([DropdownMenuLabel::new(), DropdownMenuLabel::new()]);
        assert_eq!(content.side, DropdownMenuSide::Top);
        assert_eq!(content.align, DropdownMenuAlign::End);
        assert_eq!(
            (content.side_offset, content.align_offset),
            (px(8.), px(2.))
        );
        assert_eq!(content.entries.len(), 3);

        let group = DropdownMenuGroup::new()
            .child(DropdownMenuItem::new())
            .children([DropdownMenuItem::new(), DropdownMenuItem::new()]);
        assert_eq!(group.entries.len(), 3);

        let label = DropdownMenuLabel::new().inset(true).child("My Account");
        assert!(label.inset);
        assert_eq!(label.children.len(), 1);

        let item = DropdownMenuItem::new()
            .id("profile")
            .variant(DropdownMenuItemVariant::Destructive)
            .inset(true)
            .disabled(true)
            .shortcut("⇧⌘P")
            .on_select(|_, _| {})
            .child("Profile");
        assert_eq!(item.id, ElementId::Name("profile".into()));
        assert_eq!(item.variant, DropdownMenuItemVariant::Destructive);
        assert!(item.inset && item.disabled);
        assert_eq!(item.shortcut, Some(SharedString::from("⇧⌘P")));
        assert!(item.on_select.is_some());
        assert_eq!(item.children.len(), 1);

        let checkbox = DropdownMenuCheckboxItem::new()
            .id("status")
            .checked(true)
            .on_change(|_, _, _| {})
            .inset(true)
            .disabled(true)
            .child("Status Bar");
        assert_eq!(checkbox.id, ElementId::Name("status".into()));
        assert!(checkbox.checked && checkbox.inset && checkbox.disabled);
        assert!(checkbox.on_change.is_some());
        assert_eq!(checkbox.children.len(), 1);

        let radio = DropdownMenuRadioGroup::new()
            .value("top")
            .on_change(|_, _, _| {})
            .child(DropdownMenuRadioItem::new())
            .children([DropdownMenuRadioItem::new()]);
        assert_eq!(radio.value, SharedString::from("top"));
        assert!(radio.on_change.is_some());
        assert_eq!(radio.items.len(), 2);

        let radio_item = DropdownMenuRadioItem::new()
            .id("top")
            .value("top")
            .inset(true)
            .disabled(true)
            .close_on_click(true)
            .child("Top");
        assert_eq!(radio_item.id, ElementId::Name("top".into()));
        assert_eq!(radio_item.value, SharedString::from("top"));
        assert!(radio_item.inset && radio_item.disabled && radio_item.close_on_click);
        assert_eq!(radio_item.children.len(), 1);

        let sub = DropdownMenuSub::new()
            .trigger(DropdownMenuSubTrigger::new())
            .child(DropdownMenuItem::new())
            .children([DropdownMenuItem::new()]);
        assert!(sub.trigger.is_some());
        assert_eq!(sub.entries.len(), 2);

        let sub_trigger = DropdownMenuSubTrigger::new()
            .id("invite")
            .inset(true)
            .disabled(true)
            .child("Invite users");
        assert_eq!(sub_trigger.id, ElementId::Name("invite".into()));
        assert!(sub_trigger.inset && sub_trigger.disabled);
        assert_eq!(sub_trigger.children.len(), 1);
    }

    #[test]
    fn defaults_are_closed_and_open_below_at_the_start() {
        let menu = DropdownMenu::new();
        assert!(!menu.open);
        let content = DropdownMenuContent::new();
        assert_eq!(content.side, DropdownMenuSide::Bottom);
        assert_eq!(content.align, DropdownMenuAlign::Start);
        assert_eq!(
            (content.side_offset, content.align_offset),
            (px(4.), px(0.))
        );
        assert_eq!(
            DropdownMenuItem::new().variant,
            DropdownMenuItemVariant::Default
        );
        assert!(!DropdownMenuRadioItem::new().close_on_click);
    }

    #[test]
    fn enabled_entries_go_through_groups() {
        let entries: Vec<DropdownMenuEntry> = vec![
            DropdownMenuLabel::new().into(),
            DropdownMenuGroup::new()
                .child(DropdownMenuItem::new())
                .child(DropdownMenuCheckboxItem::new().disabled(true))
                .into(),
            DropdownMenuSeparator::new().into(),
            DropdownMenuRadioGroup::new()
                .child(DropdownMenuRadioItem::new().disabled(true))
                .into(),
            DropdownMenuSub::new()
                .trigger(DropdownMenuSubTrigger::new())
                .into(),
            DropdownMenuSub::new().into(),
        ];
        assert_eq!(enabled_entries(&entries), vec![true, false, false, true]);
    }

    #[test]
    fn item_colors_follow_variant_and_highlight() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = transparent_black();
        let cases = [
            (
                &light,
                DropdownMenuItemVariant::Default,
                false,
                none,
                light.popover_foreground,
            ),
            (
                &light,
                DropdownMenuItemVariant::Default,
                true,
                light.accent,
                light.accent_foreground,
            ),
            (
                &dark,
                DropdownMenuItemVariant::Default,
                true,
                dark.accent,
                dark.accent_foreground,
            ),
            (
                &light,
                DropdownMenuItemVariant::Destructive,
                false,
                none,
                light.destructive,
            ),
            (
                &light,
                DropdownMenuItemVariant::Destructive,
                true,
                light.destructive.opacity(0.1),
                light.destructive,
            ),
            (
                &dark,
                DropdownMenuItemVariant::Destructive,
                true,
                dark.destructive.opacity(0.2),
                dark.destructive,
            ),
        ];
        for (theme, variant, highlighted, background, foreground) in cases {
            assert_eq!(
                item_colors(variant, highlighted, theme),
                ItemColors {
                    background,
                    foreground
                },
                "{variant:?} {highlighted} {:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn panel_layout_follows_the_dropdown_menu() {
        let anchor = Bounds::new(point(px(10.), px(20.)), gpui::size(px(80.), px(32.)));
        assert_eq!(
            panel_layout(Some(anchor)),
            PanelLayout {
                anchor: Some(anchor),
                match_anchor_width: true,
                root_min_width: px(128.),
                sub_min_width: px(96.),
                sub_align_offset: px(-3.),
                check_at_start: false,
                label_text_sm: false,
                reopen_on_right_click: false,
            }
        );
    }

    #[test]
    fn shortcut_turns_accent_foreground_when_highlighted() {
        let theme = Theme::light();
        assert_eq!(shortcut_color(false, &theme), theme.muted_foreground);
        assert_eq!(shortcut_color(true, &theme), theme.accent_foreground);
    }
}
