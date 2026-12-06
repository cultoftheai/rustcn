//! shadcn `<Sidebar>`.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    panic::Location,
    rc::Rc,
};

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, CursorStyle, Div, ElementId, Empty, Entity,
    FocusHandle, FontWeight, Hsla, KeyBinding, MouseButton, Pixels, SharedString, Stateful,
    StyleRefinement, TextStyleRefinement, Window, div, point, prelude::*, px, relative,
    transparent_black,
};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        input::{Input, InputState},
        separator::Separator,
        sheet::{Sheet, SheetSide},
        skeleton::Skeleton,
        tooltip::{Tooltip, TooltipAlign, TooltipSide},
    },
    icon::{Icon, IconName},
    overlay::top_layer,
    theme::{ActiveTheme, Theme},
};

mod scope;

use scope::{OpenChangeHandler, Scope, Scoped, current_scope};

gpui::actions!(sidebar, [ToggleSidebar]);

/// The key context of a [`SidebarProvider`].
const KEY_CONTEXT: &str = "Sidebar";

/// Below this window width the sidebar is a sheet (shadcn `useIsMobile`).
const MOBILE_BREAKPOINT: Pixels = px(768.);

/// The width of the sheet of the mobile sidebar (`--sidebar-width-mobile`).
const MOBILE_WIDTH: Pixels = px(288.);

/// The hover group of a [`SidebarRail`], which shows its line.
const RAIL_GROUP: &str = "sidebar-rail";

/// The hover group of a [`SidebarMenuItem`], which shows its hidden action.
const MENU_ITEM_GROUP: &str = "sidebar-menu-item";

/// Binds cmd-b (ctrl-b outside macOS) to toggle the sidebar while the focus is in a provider.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "secondary-b",
        ToggleSidebar,
        Some(KEY_CONTEXT),
    )]);
}

/// The side of the window a [`Sidebar`] sits on.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

/// The look of a [`Sidebar`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarVariant {
    /// A full-height column with a border on its inner edge.
    #[default]
    Sidebar,
    /// A rounded box with a border and a shadow, 8px from the window edges.
    Floating,
    /// A column on the sidebar background, with the [`SidebarInset`] as a rounded card.
    Inset,
}

/// How a [`Sidebar`] collapses.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarCollapsible {
    /// A collapsed sidebar takes no space.
    #[default]
    Offcanvas,
    /// A collapsed sidebar shows only its icons.
    Icon,
    /// The sidebar does not collapse.
    None,
}

/// The look of a [`SidebarMenuButton`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    /// A background and a 1px border ring.
    Outline,
}

/// The height and text size of a [`SidebarMenuButton`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Small,
    Large,
}

/// The text size of a [`SidebarMenuSubButton`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMenuSubButtonSize {
    Small,
    #[default]
    Medium,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The root of a sidebar layout: a full-size row with the [`Sidebar`] on its side and the
/// children (usually a [`SidebarInset`]) next to it. It holds the open state that the view
/// passes with [`SidebarProvider::open`] and shares it with every part inside.
///
/// Below 768px of window width the sidebar takes no space: it is a 288px [`Sheet`] that
/// the trigger and the keyboard shortcut open and close. Like shadcn's
/// `openMobile`, the provider keeps that open state itself, apart from `open`, which the
/// mobile sheet never changes.
#[derive(IntoElement)]
pub struct SidebarProvider {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    sidebar: Option<Sidebar>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The sidebar panel. Set it with [`SidebarProvider::sidebar`].
#[derive(IntoElement)]
pub struct Sidebar {
    side: SidebarSide,
    variant: SidebarVariant,
    collapsible: SidebarCollapsible,
    width: Pixels,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 28px ghost button with the panel icon that toggles the sidebar.
#[derive(IntoElement)]
pub struct SidebarTrigger {
    id: ElementId,
    style: StyleRefinement,
}

/// A 16px strip on the inner edge of the sidebar that toggles it on click. It is hidden below
/// 768px, where the sidebar is a sheet.
#[derive(IntoElement)]
pub struct SidebarRail {
    id: ElementId,
    style: StyleRefinement,
}

/// The main content next to the sidebar.
#[derive(IntoElement, Default)]
pub struct SidebarInset {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// An [`Input`] on the background color, for a search field in the sidebar.
#[derive(IntoElement)]
pub struct SidebarInput {
    id: ElementId,
    state: Option<Entity<InputState>>,
    placeholder: Option<SharedString>,
    style: StyleRefinement,
}

/// The column at the top of the sidebar.
#[derive(IntoElement, Default)]
pub struct SidebarHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The column at the bottom of the sidebar.
#[derive(IntoElement, Default)]
pub struct SidebarFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A line in the sidebar border color, 8px from the sides.
#[derive(IntoElement, Default)]
pub struct SidebarSeparator {
    style: StyleRefinement,
}

/// The scrollable column between the header and the footer.
#[derive(IntoElement)]
pub struct SidebarContent {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A section of the sidebar content.
#[derive(IntoElement, Default)]
pub struct SidebarGroup {
    action: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The muted title of a [`SidebarGroup`].
#[derive(IntoElement, Default)]
pub struct SidebarGroupLabel {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 20px button for the `action` of a [`SidebarGroup`].
#[derive(IntoElement)]
pub struct SidebarGroupAction {
    id: ElementId,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The content of a [`SidebarGroup`].
#[derive(IntoElement, Default)]
pub struct SidebarGroupContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A column of [`SidebarMenuItem`]s.
#[derive(IntoElement, Default)]
pub struct SidebarMenu {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// One entry of a [`SidebarMenu`], usually a [`SidebarMenuButton`].
#[derive(IntoElement, Default)]
pub struct SidebarMenuItem {
    action: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A full-width row button of a menu item. Without [`SidebarMenuButton::on_click`] it takes no
/// click, so it can be the trigger of a [`CollapsibleTrigger`](crate::CollapsibleTrigger) or a
/// [`DropdownMenu`](crate::DropdownMenu).
#[derive(IntoElement)]
pub struct SidebarMenuButton {
    id: ElementId,
    variant: SidebarMenuButtonVariant,
    size: SidebarMenuButtonSize,
    is_active: bool,
    disabled: bool,
    tooltip: Option<SharedString>,
    hover_bg: Option<Hsla>,
    hover_text_color: Option<Hsla>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 20px button for the `action` of a [`SidebarMenuItem`].
#[derive(IntoElement)]
pub struct SidebarMenuAction {
    id: ElementId,
    show_on_hover: bool,
    expanded: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A small label at the top right of a [`SidebarMenuItem`], such as a count.
#[derive(IntoElement, Default)]
pub struct SidebarMenuBadge {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A placeholder row of a menu while it loads.
#[derive(IntoElement)]
pub struct SidebarMenuSkeleton {
    id: ElementId,
    show_icon: bool,
    style: StyleRefinement,
}

/// A nested menu under a [`SidebarMenuItem`].
#[derive(IntoElement, Default)]
pub struct SidebarMenuSub {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// One entry of a [`SidebarMenuSub`].
#[derive(IntoElement, Default)]
pub struct SidebarMenuSubItem {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 28px row button of a [`SidebarMenuSubItem`].
#[derive(IntoElement)]
pub struct SidebarMenuSubButton {
    id: ElementId,
    size: SidebarMenuSubButtonSize,
    is_active: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    SidebarProvider,
    Sidebar,
    SidebarTrigger,
    SidebarRail,
    SidebarInset,
    SidebarInput,
    SidebarHeader,
    SidebarFooter,
    SidebarSeparator,
    SidebarContent,
    SidebarGroup,
    SidebarGroupLabel,
    SidebarGroupAction,
    SidebarGroupContent,
    SidebarMenu,
    SidebarMenuItem,
    SidebarMenuButton,
    SidebarMenuAction,
    SidebarMenuBadge,
    SidebarMenuSkeleton,
    SidebarMenuSub,
    SidebarMenuSubItem,
    SidebarMenuSubButton,
);
impl_parent_element!(
    SidebarProvider,
    Sidebar,
    SidebarInset,
    SidebarHeader,
    SidebarFooter,
    SidebarContent,
    SidebarGroup,
    SidebarGroupLabel,
    SidebarGroupAction,
    SidebarGroupContent,
    SidebarMenu,
    SidebarMenuItem,
    SidebarMenuButton,
    SidebarMenuAction,
    SidebarMenuBadge,
    SidebarMenuSub,
    SidebarMenuSubItem,
    SidebarMenuSubButton,
);

/// Implements a `#[track_caller]` `Default` that calls `new`.
macro_rules! default_from_new {
    ($($component:ty),* $(,)?) => {$(
        impl Default for $component {
            #[track_caller]
            fn default() -> Self {
                Self::new()
            }
        }
    )*};
}

default_from_new!(
    SidebarProvider,
    Sidebar,
    SidebarTrigger,
    SidebarRail,
    SidebarInput,
    SidebarContent,
    SidebarGroupAction,
    SidebarMenuButton,
    SidebarMenuAction,
    SidebarMenuSkeleton,
    SidebarMenuSubButton,
);

/// The id of the call site of a `#[track_caller]` constructor.
#[track_caller]
fn call_site() -> ElementId {
    ElementId::CodeLocation(*Location::caller())
}

impl SidebarProvider {
    /// Creates an open provider without sidebar, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            open: true,
            on_open_change: None,
            sidebar: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the focus handle of the keyboard shortcut.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Opens or collapses the sidebar.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called with the new open state when the trigger, the rail or the
    /// keyboard shortcut toggles the sidebar. Store the value and pass it to
    /// [`SidebarProvider::open`].
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the sidebar, which the provider puts on its side of the row.
    pub fn sidebar(mut self, sidebar: Sidebar) -> Self {
        self.sidebar = Some(sidebar);
        self
    }
}

impl Sidebar {
    /// Creates a 256px wide left sidebar that collapses off the window.
    pub fn new() -> Self {
        Self {
            side: SidebarSide::default(),
            variant: SidebarVariant::default(),
            collapsible: SidebarCollapsible::default(),
            width: px(256.),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the side of the window.
    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the look.
    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets how the sidebar collapses.
    pub fn collapsible(mut self, collapsible: SidebarCollapsible) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Sets the width of the open sidebar.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}

impl SidebarTrigger {
    /// Creates a trigger identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl SidebarRail {
    /// Creates a rail identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl SidebarInset {
    /// Creates empty main content.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarInput {
    /// Creates an input identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            state: None,
            placeholder: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the state that holds the text, like [`Input::state`].
    pub fn state(mut self, state: &Entity<InputState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Sets the text shown while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

impl SidebarHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarSeparator {
    /// Creates a separator.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarContent {
    /// Creates empty content identified by its call site, which keys its scroll position.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl SidebarGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows an action, usually a [`SidebarGroupAction`], at the top right of the group.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl SidebarGroupLabel {
    /// Creates an empty label.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarGroupAction {
    /// Creates an action identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl SidebarGroupContent {
    /// Creates empty group content.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarMenu {
    /// Creates an empty menu.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarMenuItem {
    /// Creates an empty menu item.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows an action, usually a [`SidebarMenuAction`], at the top right of the item.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl SidebarMenuButton {
    /// Creates a default menu button identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            variant: SidebarMenuButtonVariant::default(),
            size: SidebarMenuButtonSize::default(),
            is_active: false,
            disabled: false,
            tooltip: None,
            hover_bg: None,
            hover_text_color: None,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the background while the pointer is over the button or presses it, the sidebar
    /// accent by default. Pair it with a custom `bg`, like shadcn's `hover:bg-primary/90`.
    pub fn hover_bg(mut self, color: impl Into<Hsla>) -> Self {
        self.hover_bg = Some(color.into());
        self
    }

    /// Sets the text color while the pointer is over the button or presses it, the sidebar
    /// accent foreground by default.
    pub fn hover_text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.hover_text_color = Some(color.into());
        self
    }

    /// Sets the look.
    pub fn variant(mut self, variant: SidebarMenuButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the height and text size.
    pub fn size(mut self, size: SidebarMenuButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Marks the button as the current page: accent colors and medium weight.
    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    /// Disables the button: half opacity and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the text of the tooltip shown on the right while the sidebar is collapsed to icons.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl SidebarMenuAction {
    /// Creates an action identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            show_on_hover: false,
            expanded: false,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Hides the action until the pointer is over its item.
    pub fn show_on_hover(mut self, show_on_hover: bool) -> Self {
        self.show_on_hover = show_on_hover;
        self
    }

    /// Shows the action as the trigger of an open menu, which keeps it visible.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl SidebarMenuBadge {
    /// Creates an empty badge.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarMenuSkeleton {
    /// Creates a skeleton without icon, identified by its call site. The id also picks the width
    /// of the text placeholder.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            show_icon: false,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows a placeholder for the icon.
    pub fn show_icon(mut self, show_icon: bool) -> Self {
        self.show_icon = show_icon;
        self
    }
}

impl SidebarMenuSub {
    /// Creates an empty sub menu.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarMenuSubItem {
    /// Creates an empty sub menu item.
    pub fn new() -> Self {
        Self::default()
    }
}

impl SidebarMenuSubButton {
    /// Creates a medium sub button identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: call_site(),
            size: SidebarMenuSubButtonSize::default(),
            is_active: false,
            disabled: false,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the text size.
    pub fn size(mut self, size: SidebarMenuSubButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Marks the button as the current page.
    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    /// Disables the button: half opacity and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for SidebarProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let scope = self.scope(window, cx);
        let mut root = provider_frame(self.id, &handle).when(
            scope.variant == SidebarVariant::Inset && !scope.mobile,
            |root| root.bg(cx.theme().sidebar),
        );
        root.style().refine(&self.style);
        let root = shortcut(focus_on_press(root, handle), scope.clone());
        let sidebar = self
            .sidebar
            .map(|sidebar| Scoped::new(scope.clone(), sidebar.into_any_element()));
        let children = self
            .children
            .into_iter()
            .map(|child| Scoped::new(scope.clone(), child));
        match (scope.mobile, scope.side) {
            (false, SidebarSide::Left) => root.children(sidebar).children(children),
            _ => root.children(children).children(sidebar),
        }
    }
}

impl SidebarProvider {
    /// The state that the parts read: the open states and the settings of the sidebar.
    fn scope(&self, window: &mut Window, cx: &mut App) -> Scope {
        let sidebar = self.sidebar.as_ref();
        let open_mobile =
            window.use_keyed_state(child_id(&self.id, "open-mobile"), cx, |_, _| false);
        Scope {
            open: self.open,
            side: sidebar.map(|sidebar| sidebar.side).unwrap_or_default(),
            variant: sidebar.map(|sidebar| sidebar.variant).unwrap_or_default(),
            collapsible: sidebar
                .map(|sidebar| sidebar.collapsible)
                .unwrap_or_default(),
            on_open_change: self.on_open_change.clone(),
            mobile: window.viewport_size().width < MOBILE_BREAKPOINT,
            open_mobile: *open_mobile.read(cx),
            on_open_mobile_change: Some(Rc::new(move |open, _, cx| {
                open_mobile.update(cx, |state, cx| {
                    *state = open;
                    cx.notify();
                })
            })),
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = current_scope(cx);
        let open = scope.as_ref().is_none_or(|scope| scope.open);
        let theme = cx.theme();
        if self.collapsible == SidebarCollapsible::None {
            return self.fixed(theme);
        }
        if let Some(scope) = scope.filter(|scope| scope.mobile) {
            return self.mobile_sheet(scope, theme);
        }
        let Some(width) = sidebar_width(self.width, self.variant, self.collapsible, open) else {
            return div().hidden().into_any_element();
        };
        let mut root = container(width, self.variant, self.side, theme);
        root.style().refine(&self.style);
        root.child(inner(self.variant, theme).children(self.children))
            .into_any_element()
    }
}

impl Sidebar {
    /// The sidebar of the `None` mode: one column without border or padding.
    fn fixed(self, theme: &Theme) -> AnyElement {
        let mut root = div()
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .w(self.width)
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground);
        root.style().refine(&self.style);
        root.children(self.children).into_any_element()
    }

    /// The sidebar below 768px: a [`Sheet`] on its side, open while the provider's mobile
    /// state is. It is painted in place, so the menus of the sidebar can open inside it. Like
    /// shadcn, it ignores the style of the sidebar, which sizes the wide-window panel.
    fn mobile_sheet(self, scope: Scope, theme: &Theme) -> AnyElement {
        Sheet::new()
            .in_place()
            .open(scope.open_mobile)
            .side(sheet_side(self.side))
            .show_close_button(false)
            .on_close(move |window, cx| scope.set_open_mobile(false, window, cx))
            .w(MOBILE_WIDTH)
            .p_0()
            .bg(theme.sidebar)
            .text_color(theme.sidebar_foreground)
            .child(div().flex().flex_col().size_full().children(self.children))
            .into_any_element()
    }
}

impl RenderOnce for SidebarTrigger {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = current_scope(cx);
        let mut button = Button::new()
            .id(self.id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSmall)
            .child(Icon::new(IconName::PanelLeft))
            .when_some(scope, |button, scope| {
                button.on_click(move |_, window, cx| scope.toggle(window, cx))
            });
        button.style().refine(&self.style);
        button
    }
}

impl RenderOnce for SidebarRail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = current_scope(cx);
        if scope.as_ref().is_some_and(|scope| scope.mobile) {
            return Empty.into_any_element();
        }
        let side = scope.as_ref().map_or(SidebarSide::Left, |scope| scope.side);
        let open = scope.as_ref().is_none_or(|scope| scope.open);
        let mut rail = rail_strip(self.id, side, open);
        rail.style().refine(&self.style);
        let rail = rail
            .when_some(scope, |rail, scope| {
                rail.on_click(move |_, window, cx| scope.toggle(window, cx))
            })
            .child(rail_line(cx.theme().sidebar_border));
        top_layer(rail).into_any_element()
    }
}

impl RenderOnce for SidebarInset {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = current_scope(cx);
        let inset_variant = scope
            .as_ref()
            .is_some_and(|scope| scope.variant == SidebarVariant::Inset && !scope.mobile);
        let open = scope.is_none_or(|scope| scope.open);
        let theme = cx.theme();
        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .bg(theme.background)
            .when(inset_variant, |root| {
                root.m_2()
                    .ml_0()
                    .rounded(theme.radius_xl)
                    .shadow_sm()
                    .when(!open, |root| root.ml_2())
            });
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut input = Input::new()
            .id(self.id)
            .when_some(self.state, |input, state| input.state(&state))
            .when_some(self.placeholder, |input, placeholder| {
                input.placeholder(placeholder)
            })
            .bg(cx.theme().background);
        input.style().refine(&self.style);
        input
    }
}

impl RenderOnce for SidebarHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = padded_column();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = padded_column();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut separator = Separator::new()
            .mx_2()
            .w_auto()
            .bg(cx.theme().sidebar_border);
        separator.style().refine(&self.style);
        separator
    }
}

impl RenderOnce for SidebarContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let root = div().id(self.id).flex().flex_col().flex_1().min_h_0();
        let mut root = if icon_mode(cx) {
            root.overflow_hidden()
        } else {
            root.overflow_y_scroll()
        };
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div().relative().flex().flex_col().w_full().min_w_0().p_2();
        root.style().refine(&self.style);
        let action = self
            .action
            .filter(|_| !icon_mode(cx))
            .map(|action| div().absolute().top_3p5().right_3().child(action));
        root.children(self.children).children(action)
    }
}

impl RenderOnce for SidebarGroupLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let icon_mode = icon_mode(cx);
        let theme = cx.theme();
        let mut root = div()
            .flex()
            .flex_none()
            .items_center()
            .h_8()
            .px_2()
            .rounded(theme.radius_md)
            .text_size(theme.text_xs)
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.sidebar_foreground.opacity(0.7))
            .when(icon_mode, |root| root.mt(px(-32.)).opacity(0.));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarGroupAction {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = action_button(self.id, cx.theme());
        root.style().refine(&self.style);
        root.when_some(self.on_click, |root, handler| root.on_click(handler))
            .children(self.children)
    }
}

impl RenderOnce for SidebarGroupContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div().w_full().text_size(cx.theme().text_sm);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().flex_col().w_full().min_w_0();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarMenuItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div().relative().group(MENU_ITEM_GROUP);
        root.style().refine(&self.style);
        let action = self
            .action
            .filter(|_| !icon_mode(cx))
            .map(|action| div().absolute().top_1p5().right_1().child(action));
        root.children(self.children).children(action)
    }
}

impl RenderOnce for SidebarMenuButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let icon_mode = icon_mode(cx);
        let theme = cx.theme();
        let metrics = menu_button_metrics(self.size, icon_mode, theme);
        let colors = with_hover_colors(
            menu_button_colors(self.variant, self.is_active, theme),
            self.hover_bg,
            self.hover_text_color,
        );
        let base = menu_button_base(self.id.clone(), &metrics, &colors, theme)
            .when(self.is_active, |button| {
                button.font_weight(FontWeight::MEDIUM)
            })
            .when(icon_mode, |button| button.w_8());
        let mut button = if self.disabled {
            base.opacity(0.5).cursor_default()
        } else {
            menu_button_interactive(base, &colors, self.on_click)
        };
        refine_style(&mut button, &self.style);
        let button = button.children(self.children);
        if !shows_tooltip(icon_mode, &self.tooltip) {
            return button.into_any_element();
        }
        Tooltip::new()
            .id(child_id(&self.id, "tooltip"))
            .side(TooltipSide::Right)
            .align(TooltipAlign::Center)
            .trigger(button)
            .children(self.tooltip)
            .into_any_element()
    }
}

impl RenderOnce for SidebarMenuAction {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let show_on_hover =
            self.show_on_hover && !current_scope(cx).is_some_and(|scope| scope.mobile);
        let hidden_until_hover = show_on_hover && !self.expanded;
        let mut root = action_button(self.id, cx.theme())
            .opacity(resting_opacity(show_on_hover, self.expanded))
            .when(hidden_until_hover, |root| {
                root.group_hover(MENU_ITEM_GROUP, |style| style.opacity(1.))
            });
        root.style().refine(&self.style);
        root.when_some(self.on_click, |root, handler| root.on_click(handler))
            .children(self.children)
    }
}

impl RenderOnce for SidebarMenuBadge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let icon_mode = icon_mode(cx);
        let theme = cx.theme();
        let mut root = div()
            .absolute()
            .top_1p5()
            .right_1()
            .flex()
            .items_center()
            .justify_center()
            .h_5()
            .min_w(px(20.))
            .px_1()
            .rounded(theme.radius_md)
            .text_size(theme.text_xs)
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.sidebar_foreground)
            .when(icon_mode, |root| root.hidden());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarMenuSkeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = cx.theme().radius_md;
        let mut root = div()
            .flex()
            .items_center()
            .gap_2()
            .h_8()
            .px_2()
            .rounded(radius);
        root.style().refine(&self.style);
        let icon = self.show_icon.then(|| {
            Skeleton::new()
                .id(child_id(&self.id, "icon"))
                .size_4()
                .rounded(radius)
        });
        let text = Skeleton::new()
            .id(child_id(&self.id, "text"))
            .h_4()
            .flex_1()
            .max_w(relative(skeleton_width(&self.id)));
        root.children(icon).child(text)
    }
}

impl RenderOnce for SidebarMenuSub {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let icon_mode = icon_mode(cx);
        let mut root = div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap_1()
            .border_l_1()
            .border_color(cx.theme().sidebar_border)
            .ml(px(15.))
            .mr(px(13.))
            .px_2p5()
            .py_0p5()
            .when(icon_mode, |root| root.hidden());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarMenuSubItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().relative();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for SidebarMenuSubButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = sub_button_colors(self.is_active, theme);
        let text_size = match self.size {
            SidebarMenuSubButtonSize::Small => theme.text_xs,
            SidebarMenuSubButtonSize::Medium => theme.text_sm,
        };
        let base = sub_button_base(self.id, &colors, text_size, theme);
        let mut button = if self.disabled {
            base.opacity(0.5).cursor_default()
        } else {
            menu_button_interactive(base, &colors, self.on_click)
        };
        refine_style(&mut button, &self.style);
        button.children(self.children)
    }
}

/// Whether the parts render collapsed to their icons.
fn icon_mode(cx: &App) -> bool {
    current_scope(cx).is_some_and(|scope| scope.collapsed_to_icons())
}

/// The root row of the provider, which holds the focus of the keyboard shortcut.
fn provider_frame(id: ElementId, handle: &FocusHandle) -> Stateful<Div> {
    div()
        .id(id)
        .key_context(KEY_CONTEXT)
        .track_focus(handle)
        .flex()
        .flex_row()
        .size_full()
}

/// A mouse down on the root focuses it, unless the focus is already inside it.
fn focus_on_press(root: Stateful<Div>, handle: FocusHandle) -> Stateful<Div> {
    root.on_mouse_down(MouseButton::Left, move |_, window, cx| {
        if !handle.contains_focused(window, cx) {
            window.focus(&handle);
        }
    })
}

/// Toggles the sidebar on [`ToggleSidebar`].
fn shortcut(root: Stateful<Div>, scope: Scope) -> Stateful<Div> {
    root.on_action(move |_: &ToggleSidebar, window, cx| scope.toggle(window, cx))
}

/// The edge of the window where the mobile sheet of a sidebar on `side` appears.
fn sheet_side(side: SidebarSide) -> SheetSide {
    match side {
        SidebarSide::Left => SheetSide::Left,
        SidebarSide::Right => SheetSide::Right,
    }
}

/// The width of the sidebar, or None when it takes no space (collapsed off the window).
fn sidebar_width(
    width: Pixels,
    variant: SidebarVariant,
    collapsible: SidebarCollapsible,
    open: bool,
) -> Option<Pixels> {
    if open {
        return Some(width);
    }
    match (collapsible, variant) {
        (SidebarCollapsible::Offcanvas, _) => None,
        (SidebarCollapsible::None, _) => Some(width),
        (SidebarCollapsible::Icon, SidebarVariant::Sidebar) => Some(px(48.)),
        (SidebarCollapsible::Icon, _) => Some(px(66.)),
    }
}

/// An edge of the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    Left,
    Right,
}

/// The edge with the 1px border: the inner edge of a `Sidebar` variant, none otherwise.
fn border_edge(variant: SidebarVariant, side: SidebarSide) -> Option<Edge> {
    match (variant, side) {
        (SidebarVariant::Sidebar, SidebarSide::Left) => Some(Edge::Right),
        (SidebarVariant::Sidebar, SidebarSide::Right) => Some(Edge::Left),
        _ => None,
    }
}

/// The outer box of the sidebar: its width, its border and the padding of the floating and
/// inset variants.
fn container(width: Pixels, variant: SidebarVariant, side: SidebarSide, theme: &Theme) -> Div {
    let root = div()
        .relative()
        .flex()
        .flex_none()
        .h_full()
        .w(width)
        .text_color(theme.sidebar_foreground)
        .when(variant != SidebarVariant::Sidebar, |root| root.p_2());
    match border_edge(variant, side) {
        Some(Edge::Left) => root.border_l_1().border_color(theme.border),
        Some(Edge::Right) => root.border_r_1().border_color(theme.border),
        None => root,
    }
}

/// The column on the sidebar background that holds the parts; a rounded box with a ring and a
/// shadow in the floating variant.
fn inner(variant: SidebarVariant, theme: &Theme) -> Div {
    let root = div().flex().flex_col().size_full().bg(theme.sidebar);
    if variant != SidebarVariant::Floating {
        return root;
    }
    let mut root = root.rounded(theme.radius_lg).shadow_sm();
    root.style()
        .box_shadow
        .get_or_insert_with(Vec::new)
        .push(ring(theme.sidebar_border));
    root
}

/// A 1px ring around a box, like `ring-1` or `shadow-[0_0_0_1px_...]`.
fn ring(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
    }
}

/// The 16px clickable strip of the rail, centered on the inner edge of the sidebar.
fn rail_strip(id: ElementId, side: SidebarSide, open: bool) -> Stateful<Div> {
    let rail = div()
        .id(id)
        .group(RAIL_GROUP)
        .absolute()
        .top_0()
        .bottom_0()
        .w_4()
        .cursor(rail_cursor(side, open));
    match side {
        SidebarSide::Left => rail.right(px(-8.)),
        SidebarSide::Right => rail.left(px(-8.)),
    }
}

/// The 2px line in the middle of the rail, shown while the rail is hovered.
fn rail_line(color: Hsla) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(7.))
        .w(px(2.))
        .group_hover(RAIL_GROUP, move |style| style.bg(color))
}

/// The resize arrow of the rail: it points where a click moves the inner edge.
fn rail_cursor(side: SidebarSide, open: bool) -> CursorStyle {
    if (side == SidebarSide::Left) == open {
        CursorStyle::ResizeLeft
    } else {
        CursorStyle::ResizeRight
    }
}

/// The column of the header and the footer.
fn padded_column() -> Div {
    div().flex().flex_col().gap_2().p_2()
}

/// The 20px square button of the group and menu actions.
fn action_button(id: ElementId, theme: &Theme) -> Stateful<Div> {
    let (background, foreground) = (theme.sidebar_accent, theme.sidebar_accent_foreground);
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size_5()
        .rounded(theme.radius_md)
        .text_color(theme.sidebar_foreground)
        .hover(move |style| style.bg(background).text_color(foreground))
}

/// The opacity of a menu action while its item is not hovered.
fn resting_opacity(show_on_hover: bool, expanded: bool) -> f32 {
    if show_on_hover && !expanded { 0. } else { 1. }
}

/// Whether a menu button shows its tooltip: only collapsed to icons, and only with a text.
fn shows_tooltip(icon_mode: bool, tooltip: &Option<SharedString>) -> bool {
    icon_mode && tooltip.is_some()
}

/// The height, text size and padding of a menu button.
#[derive(Debug, PartialEq)]
struct MenuButtonMetrics {
    height: Pixels,
    text_size: Pixels,
    padding: Pixels,
}

/// The nova dimensions of each size; collapsed to icons, every size is a 32px square.
fn menu_button_metrics(
    size: SidebarMenuButtonSize,
    icon_mode: bool,
    theme: &Theme,
) -> MenuButtonMetrics {
    let (height, text_size) = match size {
        SidebarMenuButtonSize::Default => (px(32.), theme.text_sm),
        SidebarMenuButtonSize::Small => (px(28.), theme.text_xs),
        SidebarMenuButtonSize::Large => (px(48.), theme.text_sm),
    };
    let padding = if icon_mode && size == SidebarMenuButtonSize::Large {
        px(0.)
    } else {
        px(8.)
    };
    MenuButtonMetrics {
        height: if icon_mode { px(32.) } else { height },
        text_size,
        padding,
    }
}

/// The colors of a menu or sub button; the rings are 1px box shadows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MenuButtonColors {
    background: Hsla,
    foreground: Option<Hsla>,
    hover_background: Hsla,
    hover_foreground: Hsla,
    shadow: Option<Hsla>,
    hover_shadow: Option<Hsla>,
}

/// The colors of a menu button variant, with the accent colors while it is active.
fn menu_button_colors(
    variant: SidebarMenuButtonVariant,
    is_active: bool,
    theme: &Theme,
) -> MenuButtonColors {
    let default = MenuButtonColors {
        background: transparent_black(),
        foreground: None,
        hover_background: theme.sidebar_accent,
        hover_foreground: theme.sidebar_accent_foreground,
        shadow: None,
        hover_shadow: None,
    };
    let colors = match variant {
        SidebarMenuButtonVariant::Default => default,
        SidebarMenuButtonVariant::Outline => MenuButtonColors {
            background: theme.background,
            shadow: Some(theme.sidebar_border),
            hover_shadow: Some(theme.sidebar_accent),
            ..default
        },
    };
    if !is_active {
        return colors;
    }
    MenuButtonColors {
        background: theme.sidebar_accent,
        foreground: Some(theme.sidebar_accent_foreground),
        ..colors
    }
}

/// `colors` with the hover background and text color the caller set, if any.
fn with_hover_colors(
    colors: MenuButtonColors,
    background: Option<Hsla>,
    foreground: Option<Hsla>,
) -> MenuButtonColors {
    MenuButtonColors {
        hover_background: background.unwrap_or(colors.hover_background),
        hover_foreground: foreground.unwrap_or(colors.hover_foreground),
        ..colors
    }
}

/// The colors of a sub button: the sidebar text color, and the accent colors while it is active.
fn sub_button_colors(is_active: bool, theme: &Theme) -> MenuButtonColors {
    let colors = menu_button_colors(SidebarMenuButtonVariant::Default, is_active, theme);
    MenuButtonColors {
        foreground: colors.foreground.or(Some(theme.sidebar_foreground)),
        ..colors
    }
}

/// The row of a menu button with its size and resting colors.
fn menu_button_base(
    id: ElementId,
    metrics: &MenuButtonMetrics,
    colors: &MenuButtonColors,
    theme: &Theme,
) -> Stateful<Div> {
    row_button(id, colors, theme)
        .w_full()
        .h(metrics.height)
        .p(metrics.padding)
        .text_size(metrics.text_size)
}

/// The row of a sub button, moved 1px to the left over the border of the sub menu.
fn sub_button_base(
    id: ElementId,
    colors: &MenuButtonColors,
    text_size: Pixels,
    theme: &Theme,
) -> Stateful<Div> {
    row_button(id, colors, theme)
        .h_7()
        .min_w_0()
        .px_2()
        .ml(px(-1.))
        .mr(px(1.))
        .text_size(text_size)
}

/// What menu and sub buttons share: a clipped row with 8px gaps and rounded corners.
fn row_button(id: ElementId, colors: &MenuButtonColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .whitespace_nowrap()
        .rounded(theme.radius_md)
        .bg(colors.background)
        .when_some(colors.foreground, |button, color| button.text_color(color))
        .when_some(colors.shadow, |button, color| {
            button.shadow(vec![ring(color)])
        })
}

/// The hover and press colors and the click handler of an enabled menu or sub button.
fn menu_button_interactive(
    mut button: Stateful<Div>,
    colors: &MenuButtonColors,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    let text = button.style().text.clone();
    let hover_text = text.clone();
    let (background, foreground) = (colors.hover_background, colors.hover_foreground);
    let hover_shadow = colors.hover_shadow;
    button
        .hover(move |style| {
            let style = pressed_style(style, hover_text, background, foreground);
            match hover_shadow {
                Some(color) => style.shadow(vec![ring(color)]),
                None => style,
            }
        })
        .active(move |style| pressed_style(style, text, background, foreground))
        .when_some(on_click, |button, handler| button.on_click(handler))
}

/// The hover colors over the button's own text style. GPUI replaces the whole text style of an
/// element with the one of its hover or active style, so a bare `text_color` there would drop
/// the text size of the button while the pointer is over it.
fn pressed_style(
    style: StyleRefinement,
    text: Option<TextStyleRefinement>,
    background: Hsla,
    foreground: Hsla,
) -> StyleRefinement {
    let mut style = style.bg(background);
    let mut text = text.unwrap_or_default();
    text.color = Some(foreground);
    style.text = Some(text);
    style
}

/// Applies the user style after the base styles. GPUI replaces the whole text style of an
/// element on refine, so a user `text_color` would drop the text size of the button: the user
/// text properties are merged into the base ones instead (see `button.rs`).
fn refine_style(root: &mut Stateful<Div>, style: &StyleRefinement) {
    let mut text = root.style().text.clone().unwrap_or_default();
    if let Some(user_text) = &style.text {
        text.refine(user_text);
    }
    root.style().refine(style);
    root.style().text = Some(text);
}

/// The fraction of the row that the text placeholder of a skeleton takes, from 0.5 to 0.9.
/// shadcn picks it at random once; it is derived from the id here so that it stays the same.
fn skeleton_width(id: &ElementId) -> f32 {
    let mut hasher = DefaultHasher::new();
    id.hash(&mut hasher);
    0.5 + (hasher.finish() % 41) as f32 / 100.
}

fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caller_hover_colors_replace_the_accent() {
        let theme = Theme::light();
        let colors = menu_button_colors(SidebarMenuButtonVariant::Default, false, &theme);
        let custom = with_hover_colors(colors, Some(theme.primary), Some(theme.primary_foreground));
        assert_eq!(
            (custom.hover_background, custom.hover_foreground),
            (theme.primary, theme.primary_foreground)
        );
        assert_eq!(with_hover_colors(colors, None, None), colors);
    }

    #[test]
    fn pressed_style_keeps_the_text_size() {
        let text = TextStyleRefinement {
            font_size: Some(px(14.).into()),
            ..Default::default()
        };
        let foreground = Theme::light().sidebar_accent_foreground;
        let style = pressed_style(
            StyleRefinement::default(),
            Some(text),
            foreground,
            foreground,
        );
        let text = style.text.unwrap_or_default();
        assert_eq!(text.font_size, Some(px(14.).into()));
        assert_eq!(text.color, Some(foreground));
    }

    #[test]
    fn provider_setters_store_values() {
        let provider = SidebarProvider::new();
        assert!(provider.open);
        assert!(provider.on_open_change.is_none());
        assert!(provider.sidebar.is_none());
        let provider = SidebarProvider::new()
            .id("app")
            .open(false)
            .on_open_change(|_, _, _| {})
            .sidebar(Sidebar::new().side(SidebarSide::Right));
        assert_eq!(provider.id, ElementId::Name("app".into()));
        assert!(!provider.open);
        assert!(provider.on_open_change.is_some());
        assert_eq!(
            provider.sidebar.map(|sidebar| sidebar.side),
            Some(SidebarSide::Right)
        );
    }

    #[test]
    fn sidebar_width_follows_mode_variant_and_state() {
        let width = px(256.);
        let cases = [
            (
                SidebarCollapsible::Offcanvas,
                SidebarVariant::Sidebar,
                true,
                Some(256.),
            ),
            (
                SidebarCollapsible::Offcanvas,
                SidebarVariant::Floating,
                false,
                None,
            ),
            (
                SidebarCollapsible::Icon,
                SidebarVariant::Sidebar,
                true,
                Some(256.),
            ),
            (
                SidebarCollapsible::Icon,
                SidebarVariant::Sidebar,
                false,
                Some(48.),
            ),
            (
                SidebarCollapsible::Icon,
                SidebarVariant::Floating,
                false,
                Some(66.),
            ),
            (
                SidebarCollapsible::Icon,
                SidebarVariant::Inset,
                false,
                Some(66.),
            ),
            (
                SidebarCollapsible::None,
                SidebarVariant::Sidebar,
                false,
                Some(256.),
            ),
        ];
        for (collapsible, variant, open, expected) in cases {
            assert_eq!(
                sidebar_width(width, variant, collapsible, open),
                expected.map(px),
                "{collapsible:?} {variant:?} {open}"
            );
        }
        assert_eq!(
            sidebar_width(
                px(320.),
                SidebarVariant::Sidebar,
                SidebarCollapsible::Icon,
                true
            ),
            Some(px(320.))
        );
    }

    #[test]
    fn sidebar_border_follows_variant_and_side() {
        let cases = [
            (
                SidebarVariant::Sidebar,
                SidebarSide::Left,
                Some(Edge::Right),
            ),
            (
                SidebarVariant::Sidebar,
                SidebarSide::Right,
                Some(Edge::Left),
            ),
            (SidebarVariant::Floating, SidebarSide::Left, None),
            (SidebarVariant::Inset, SidebarSide::Right, None),
        ];
        for (variant, side, expected) in cases {
            assert_eq!(border_edge(variant, side), expected, "{variant:?} {side:?}");
        }
    }

    #[test]
    fn menu_button_colors_use_sidebar_tokens() {
        let theme = Theme::light();
        let default = menu_button_colors(SidebarMenuButtonVariant::Default, false, &theme);
        assert_eq!(
            default,
            MenuButtonColors {
                background: transparent_black(),
                foreground: None,
                hover_background: theme.sidebar_accent,
                hover_foreground: theme.sidebar_accent_foreground,
                shadow: None,
                hover_shadow: None,
            }
        );
        let outline = menu_button_colors(SidebarMenuButtonVariant::Outline, false, &theme);
        assert_eq!(
            (outline.background, outline.shadow, outline.hover_shadow),
            (
                theme.background,
                Some(theme.sidebar_border),
                Some(theme.sidebar_accent)
            )
        );
        for variant in [
            SidebarMenuButtonVariant::Default,
            SidebarMenuButtonVariant::Outline,
        ] {
            let active = menu_button_colors(variant, true, &theme);
            assert_eq!(
                (active.background, active.foreground),
                (theme.sidebar_accent, Some(theme.sidebar_accent_foreground)),
                "{variant:?}"
            );
        }
        assert_eq!(
            sub_button_colors(false, &theme).foreground,
            Some(theme.sidebar_foreground)
        );
    }

    #[test]
    fn menu_button_metrics_follow_size_and_icon_mode() {
        let theme = Theme::light();
        let cases = [
            (
                SidebarMenuButtonSize::Default,
                false,
                32.,
                theme.text_sm,
                8.,
            ),
            (SidebarMenuButtonSize::Small, false, 28., theme.text_xs, 8.),
            (SidebarMenuButtonSize::Large, false, 48., theme.text_sm, 8.),
            (SidebarMenuButtonSize::Default, true, 32., theme.text_sm, 8.),
            (SidebarMenuButtonSize::Large, true, 32., theme.text_sm, 0.),
        ];
        for (size, icon_mode, height, text_size, padding) in cases {
            assert_eq!(
                menu_button_metrics(size, icon_mode, &theme),
                MenuButtonMetrics {
                    height: px(height),
                    text_size,
                    padding: px(padding),
                },
                "{size:?} {icon_mode}"
            );
        }
    }

    #[test]
    fn tooltip_shows_only_in_icon_mode() {
        let tooltip = Some(SharedString::from("Playground"));
        assert!(shows_tooltip(true, &tooltip));
        assert!(!shows_tooltip(false, &tooltip));
        assert!(!shows_tooltip(true, &None));
    }

    #[test]
    fn menu_action_opacity() {
        assert_eq!(resting_opacity(false, false), 1.);
        assert_eq!(resting_opacity(true, false), 0.);
        assert_eq!(resting_opacity(true, true), 1.);
    }

    #[test]
    fn skeleton_width_is_between_50_and_90_percent() {
        for ix in 0..100usize {
            let width = skeleton_width(&ElementId::from(("skeleton", ix)));
            assert!((0.5..=0.9).contains(&width), "{ix}: {width}");
        }
        let id = ElementId::from(("skeleton", 1usize));
        assert_eq!(skeleton_width(&id), skeleton_width(&id));
    }

    #[test]
    fn rail_cursor_points_where_the_sidebar_moves() {
        let cases = [
            (SidebarSide::Left, true, CursorStyle::ResizeLeft),
            (SidebarSide::Left, false, CursorStyle::ResizeRight),
            (SidebarSide::Right, true, CursorStyle::ResizeRight),
            (SidebarSide::Right, false, CursorStyle::ResizeLeft),
        ];
        for (side, open, expected) in cases {
            assert_eq!(rail_cursor(side, open), expected, "{side:?} {open}");
        }
    }
}
