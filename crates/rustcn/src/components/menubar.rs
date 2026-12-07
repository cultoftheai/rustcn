//! shadcn `<Menubar>`: a visually persistent row of menus, like the menu bar of a desktop app.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Entity, FontWeight, Hsla, MouseButton, Pixels,
    SharedString, StyleRefinement, Window, anchored, div, prelude::*, px, transparent_black,
};

use super::dropdown_menu::{
    self, CloseSubmenu, DropdownMenuAlign, DropdownMenuCheckboxItem, DropdownMenuContent,
    DropdownMenuEntry, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSide, DropdownMenuSub, DropdownMenuSubTrigger, MenuState, OpenChangeHandler,
    OpenSubmenu, PanelLayout,
};
use crate::overlay::top_layer;
use crate::theme::{ActiveTheme, Theme};

/// The [`DropdownMenuSide`] enum under its menubar name.
pub type MenubarSide = DropdownMenuSide;
/// The [`DropdownMenuAlign`] enum under its menubar name.
pub type MenubarAlign = DropdownMenuAlign;
/// The [`DropdownMenuItemVariant`] enum under its menubar name.
pub type MenubarItemVariant = DropdownMenuItemVariant;
/// The [`DropdownMenuEntry`] type under its menubar name.
pub type MenubarEntry = DropdownMenuEntry;
/// The [`DropdownMenuGroup`] part under its menubar name.
pub type MenubarGroup = DropdownMenuGroup;
/// The [`DropdownMenuLabel`] part under its menubar name.
pub type MenubarLabel = DropdownMenuLabel;
/// The [`DropdownMenuItem`] part under its menubar name.
pub type MenubarItem = DropdownMenuItem;
/// The [`DropdownMenuCheckboxItem`] part under its menubar name.
pub type MenubarCheckboxItem = DropdownMenuCheckboxItem;
/// The [`DropdownMenuRadioGroup`] part under its menubar name.
pub type MenubarRadioGroup = DropdownMenuRadioGroup;
/// The [`DropdownMenuRadioItem`] part under its menubar name.
pub type MenubarRadioItem = DropdownMenuRadioItem;
/// The [`DropdownMenuSeparator`] part under its menubar name.
pub type MenubarSeparator = DropdownMenuSeparator;
/// The [`DropdownMenuSub`] part under its menubar name.
pub type MenubarSub = DropdownMenuSub;
/// The [`DropdownMenuSubTrigger`] part under its menubar name.
pub type MenubarSubTrigger = DropdownMenuSubTrigger;

/// A bordered row of menus. It keeps which menu is open itself, keyed by its id, which defaults
/// to the call site of [`Menubar::new`]. A click on a trigger opens its menu; while a menu is
/// open, hovering another trigger or pressing Right and Left switches menus.
#[derive(IntoElement)]
pub struct Menubar {
    id: ElementId,
    style: StyleRefinement,
    menus: Vec<MenubarMenu>,
}

/// One menu of a [`Menubar`]: the label of its trigger and its content.
#[derive(Default)]
pub struct MenubarMenu {
    trigger: Option<AnyElement>,
    content: Option<MenubarContent>,
}

/// The panel of a [`MenubarMenu`]: its entries, and where it opens.
pub struct MenubarContent {
    side: MenubarSide,
    align: MenubarAlign,
    side_offset: Pixels,
    align_offset: Pixels,
    style: StyleRefinement,
    entries: Vec<MenubarEntry>,
}

impl_styled!(Menubar, MenubarContent);

impl Default for Menubar {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Menubar {
    /// Creates an empty menubar identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            style: StyleRefinement::default(),
            menus: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the open menu.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Adds a menu.
    pub fn child(mut self, menu: MenubarMenu) -> Self {
        self.menus.push(menu);
        self
    }

    /// Adds menus.
    pub fn children(mut self, menus: impl IntoIterator<Item = MenubarMenu>) -> Self {
        self.menus.extend(menus);
        self
    }
}

impl MenubarMenu {
    /// Creates a menu without trigger and content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the label of the trigger. A menu without trigger is not shown.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets the content. A menu has one content: a second call replaces the first.
    pub fn child(mut self, content: MenubarContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl MenubarContent {
    /// Creates an empty panel that opens 8px below its trigger, 4px left of it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the side of the trigger the panel opens on.
    pub fn side(mut self, side: MenubarSide) -> Self {
        self.side = side;
        self
    }

    /// Sets which edges of the panel and the trigger line up.
    pub fn align(mut self, align: MenubarAlign) -> Self {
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
    pub fn child(mut self, entry: impl Into<MenubarEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Adds entries.
    pub fn children(mut self, entries: impl IntoIterator<Item = impl Into<MenubarEntry>>) -> Self {
        self.entries.extend(entries.into_iter().map(Into::into));
        self
    }

    /// The same content as a [`DropdownMenuContent`], with the user style.
    fn into_dropdown(self) -> DropdownMenuContent {
        let mut menu = DropdownMenuContent::new()
            .side(self.side)
            .align(self.align)
            .side_offset(self.side_offset)
            .align_offset(self.align_offset)
            .children(self.entries);
        menu.style().refine(&self.style);
        menu
    }
}

impl Default for MenubarContent {
    fn default() -> Self {
        Self {
            side: MenubarSide::Bottom,
            align: MenubarAlign::Start,
            side_offset: px(8.),
            align_offset: px(-4.),
            style: StyleRefinement::default(),
            entries: Vec::new(),
        }
    }
}

impl RenderOnce for Menubar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<usize>);
        let menus: Vec<MenubarMenu> = self
            .menus
            .into_iter()
            .filter(|menu| menu.trigger.is_some())
            .collect();
        let open = (*state.read(cx)).filter(|ix| *ix < menus.len());
        let bar = Bar {
            menus: use_menu_states(&self.id, menus.len(), open, window, cx),
            id: self.id,
            open,
            state,
            theme: cx.theme().clone(),
        };
        let (triggers, content) = bar.triggers(menus, cx);
        let overlay = open
            .zip(content)
            .map(|(ix, content)| bar.overlay(ix, content, window, cx));
        let zones = overlay.is_some().then(|| bar.zones(cx));
        bar.root(&self.style)
            .children(triggers)
            .children(overlay)
            .children(zones.into_iter().flatten())
    }
}

/// What the parts of a menubar share while it renders.
struct Bar {
    id: ElementId,
    /// The keyed state: the index of the open menu.
    state: Entity<Option<usize>>,
    open: Option<usize>,
    menus: Vec<Entity<MenuState>>,
    theme: Theme,
}

impl Bar {
    /// The bordered row, with the user style and the arrow keys that switch menus.
    fn root(&self, style: &StyleRefinement) -> Div {
        let theme = &self.theme;
        let mut root = div()
            .flex()
            .items_center()
            .h(px(32.))
            .gap_0p5()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .p(px(3.));
        root.style().refine(style);
        self.navigation(root)
    }

    /// Right and Left that the open menu did not use open the next and previous menu.
    fn navigation(&self, root: Div) -> Div {
        let Some(ix) = self.open else {
            return root;
        };
        let count = self.menus.len();
        let (next, previous) = (self.state.clone(), self.state.clone());
        root.on_action(move |_: &OpenSubmenu, _, cx| {
            set_open(&next, Some(neighbor(ix, count, true)), cx)
        })
        .on_action(move |_: &CloseSubmenu, _, cx| {
            set_open(&previous, Some(neighbor(ix, count, false)), cx)
        })
    }

    /// The trigger of every menu, and the content of the open menu.
    fn triggers(
        &self,
        menus: Vec<MenubarMenu>,
        cx: &App,
    ) -> (Vec<AnyElement>, Option<MenubarContent>) {
        let mut open_content = None;
        let triggers = menus
            .into_iter()
            .enumerate()
            .map(|(ix, MenubarMenu { trigger, content })| {
                let element = self.trigger(ix, trigger, content.is_some(), cx);
                if self.open == Some(ix) {
                    open_content = content;
                }
                element
            })
            .collect();
        (triggers, open_content)
    }

    /// The trigger box of menu `ix`. It stores its bounds and opens its menu on a click.
    fn trigger(
        &self,
        ix: usize,
        label: Option<AnyElement>,
        has_content: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = &self.theme;
        let background = trigger_background(self.open == Some(ix), theme);
        let state = self.state.clone();
        let button = div()
            .id(child_id(&self.id, format!("trigger-{ix}")))
            .flex()
            .items_center()
            .rounded(theme.radius_sm)
            .px_1p5()
            .py(px(2.))
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .bg(background.base)
            .hover(move |style| style.bg(background.hover))
            .when(has_content, |button| {
                button.on_click(move |_, _, cx| set_open(&state, clicked(None, ix), cx))
            })
            .children(label);
        let bounds = self.menus[ix].read(cx).trigger_bounds.clone();
        div()
            .flex()
            .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
            .child(button)
            .into_any_element()
    }

    /// The panels of the open menu `ix`. Closing them closes the menu.
    fn overlay(
        &self,
        ix: usize,
        content: MenubarContent,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let menu = &self.menus[ix];
        let state = self.state.clone();
        let on_open_change: OpenChangeHandler = Rc::new(move |open, _, cx| {
            if !open {
                set_open(&state, None, cx);
            }
        });
        let layout = panel_layout(menu.read(cx).trigger_bounds.get());
        dropdown_menu::overlay(
            &menu_id(&self.id, ix),
            menu,
            Some(on_open_change),
            content.into_dropdown(),
            layout,
            window,
            cx,
        )
    }

    /// The invisible zones over the triggers, above the layer of the open menu.
    fn zones(&self, cx: &App) -> Vec<AnyElement> {
        self.menus
            .iter()
            .enumerate()
            .filter_map(|(ix, menu)| Some(self.zone(ix, menu.read(cx).trigger_bounds.get()?)))
            .collect()
    }

    /// The zone over trigger `ix`: hovering it switches to its menu, a mouse down toggles it.
    fn zone(&self, ix: usize, bounds: Bounds<Pixels>) -> AnyElement {
        let (hover, press) = (self.state.clone(), self.state.clone());
        let open = self.open;
        let zone = div()
            .id(child_id(&self.id, format!("zone-{ix}")))
            .w(bounds.size.width)
            .h(bounds.size.height)
            .occlude()
            .on_hover(move |hovered, _, cx| {
                if *hovered {
                    set_open(&hover, Some(ix), cx);
                }
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                set_open(&press, clicked(open, ix), cx)
            });
        top_layer(anchored().position(bounds.origin).child(zone))
            .with_priority(2)
            .into_any_element()
    }
}

/// The menu state of each of `count` menus. The closed menus are synced first, so that a
/// closing menu gives the focus back before the opening menu takes it.
fn use_menu_states(
    id: &ElementId,
    count: usize,
    open: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Entity<MenuState>> {
    let mut states: Vec<(usize, Entity<MenuState>)> = (0..count)
        .filter(|ix| Some(*ix) != open)
        .chain(open)
        .map(|ix| {
            let state =
                dropdown_menu::use_menu_state(&menu_id(id, ix), open == Some(ix), window, cx);
            (ix, state)
        })
        .collect();
    states.sort_by_key(|(ix, _)| *ix);
    states.into_iter().map(|(_, state)| state).collect()
}

fn set_open(state: &Entity<Option<usize>>, open: Option<usize>, cx: &mut App) {
    state.update(cx, |state, cx| {
        *state = open;
        cx.notify();
    })
}

fn menu_id(id: &ElementId, ix: usize) -> ElementId {
    child_id(id, format!("menu-{ix}"))
}

fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// The open menu after a click on trigger `ix`: closed when `ix` was open, else `ix`.
fn clicked(open: Option<usize>, ix: usize) -> Option<usize> {
    if open == Some(ix) { None } else { Some(ix) }
}

/// The index after (or before) `ix` among `count` menus, wrapping around.
fn neighbor(ix: usize, count: usize, forward: bool) -> usize {
    if forward {
        (ix + 1) % count
    } else {
        (ix + count - 1) % count
    }
}

/// The background of a trigger, and its background while hovered.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TriggerBackground {
    base: Hsla,
    hover: Hsla,
}

/// Muted while its menu is open or while hovered, else transparent.
fn trigger_background(open: bool, theme: &Theme) -> TriggerBackground {
    TriggerBackground {
        base: if open {
            theme.muted
        } else {
            transparent_black()
        },
        hover: theme.muted,
    }
}

/// Trigger width, 144px root minimum, 128px sub minimum, -3px sub offset, the check at the
/// start of checkbox and radio items, small labels.
fn panel_layout(anchor: Option<Bounds<Pixels>>) -> PanelLayout {
    PanelLayout {
        anchor,
        match_anchor_width: true,
        root_min_width: px(144.),
        sub_min_width: px(128.),
        sub_align_offset: px(-3.),
        check_at_start: true,
        label_text_sm: true,
        reopen_on_right_click: false,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn setters_store_values() {
        let bar = Menubar::new()
            .id("bar")
            .child(MenubarMenu::new())
            .children([MenubarMenu::new(), MenubarMenu::new()]);
        assert_eq!(bar.id, ElementId::Name("bar".into()));
        assert_eq!(bar.menus.len(), 3);

        let menu = MenubarMenu::new()
            .trigger("File")
            .child(MenubarContent::new());
        assert!(menu.trigger.is_some());
        assert!(menu.content.is_some());

        let content = MenubarContent::new()
            .side(MenubarSide::Top)
            .align(MenubarAlign::End)
            .side_offset(px(2.))
            .align_offset(px(6.))
            .child(MenubarSeparator::new())
            .children([MenubarItem::new(), MenubarItem::new()]);
        assert_eq!(content.side, MenubarSide::Top);
        assert_eq!(content.align, MenubarAlign::End);
        assert_eq!(
            (content.side_offset, content.align_offset),
            (px(2.), px(6.))
        );
        assert_eq!(content.entries.len(), 3);
    }

    #[test]
    fn ids_default_to_call_site() {
        let first = Menubar::new();
        let second = Menubar::default();
        assert!(matches!(first.id, ElementId::CodeLocation(_)));
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn defaults_open_below_at_the_start() {
        let content = MenubarContent::new();
        assert_eq!(content.side, MenubarSide::Bottom);
        assert_eq!(content.align, MenubarAlign::Start);
        assert_eq!(
            (content.side_offset, content.align_offset),
            (px(8.), px(-4.))
        );
    }

    #[test]
    fn panel_layout_follows_the_menubar() {
        let anchor = Bounds::new(point(px(10.), px(20.)), size(px(40.), px(24.)));
        assert_eq!(
            panel_layout(Some(anchor)),
            PanelLayout {
                anchor: Some(anchor),
                match_anchor_width: true,
                root_min_width: px(144.),
                sub_min_width: px(128.),
                sub_align_offset: px(-3.),
                check_at_start: true,
                label_text_sm: true,
                reopen_on_right_click: false,
            }
        );
    }

    #[test]
    fn trigger_background_is_muted_while_open_or_hovered() {
        let theme = Theme::light();
        assert_eq!(
            trigger_background(false, &theme),
            TriggerBackground {
                base: transparent_black(),
                hover: theme.muted
            }
        );
        assert_eq!(
            trigger_background(true, &theme),
            TriggerBackground {
                base: theme.muted,
                hover: theme.muted
            }
        );
    }

    #[test]
    fn clicked_toggles_the_menu() {
        assert_eq!(clicked(None, 1), Some(1));
        assert_eq!(clicked(Some(0), 1), Some(1));
        assert_eq!(clicked(Some(1), 1), None);
    }

    #[test]
    fn neighbor_wraps_around() {
        assert_eq!(neighbor(0, 3, true), 1);
        assert_eq!(neighbor(2, 3, true), 0);
        assert_eq!(neighbor(1, 3, false), 0);
        assert_eq!(neighbor(0, 3, false), 2);
    }
}
