//! shadcn `<NavigationMenu>`: a row of triggers that open their content below them.

use std::panic::Location;

use gpui::{
    AnyElement, App, Bounds, BoxShadow, ClickEvent, Div, ElementId, Entity, FontWeight, Hsla,
    Pixels, Point, Stateful, StyleRefinement, Window, anchored, black, div, point, prelude::*, px,
    transparent_black,
};

use crate::{
    icon::{Icon, IconName},
    overlay::top_layer,
    theme::{ActiveTheme, Theme},
};

mod lifecycle;

use lifecycle::{
    MenuState, click, content_probe, dismiss, hover_content, hover_trigger, row_probe, shown,
    trigger_probe,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Which edges of the content and its trigger line up.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationMenuAlign {
    #[default]
    Start,
    Center,
    End,
}

/// A row of [`NavigationMenuItem`]s. Hovering the trigger of an item opens its content below
/// it, and a click keeps it open. The menu keeps which item is open itself, keyed by its id;
/// set [`NavigationMenu::id`] when creating menus in a loop. The style attributes style the
/// row.
#[derive(IntoElement)]
pub struct NavigationMenu {
    id: ElementId,
    align: NavigationMenuAlign,
    style: StyleRefinement,
    items: Vec<NavigationMenuItem>,
}

/// One entry of a [`NavigationMenu`]. With a trigger, the row shows the trigger and the
/// children are the content that opens below it. Without a trigger, the row shows the
/// children in place. The style attributes style the box of the item in the row.
#[derive(Default)]
pub struct NavigationMenuItem {
    trigger: Option<AnyElement>,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A clickable row in the content of an item, or in the row of the menu with
/// [`NavigationMenuLink::trigger_style`].
#[derive(IntoElement)]
pub struct NavigationMenuLink {
    id: ElementId,
    active: bool,
    trigger_style: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(NavigationMenu, NavigationMenuItem, NavigationMenuLink);
impl_parent_element!(NavigationMenuItem, NavigationMenuLink);

impl Default for NavigationMenu {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl NavigationMenu {
    /// Creates a menu without items, identified by its call site, with its content aligned to
    /// the start of the trigger.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            align: NavigationMenuAlign::default(),
            style: StyleRefinement::default(),
            items: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the open item.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets which edges of the content and its trigger line up.
    pub fn align(mut self, align: NavigationMenuAlign) -> Self {
        self.align = align;
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: NavigationMenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = NavigationMenuItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl NavigationMenuItem {
    /// Creates an item without trigger and without children.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the label of the trigger that opens the children below it.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Disables the trigger: dimmed, and it never opens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Default for NavigationMenuLink {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl NavigationMenuLink {
    /// Creates an inactive link without handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            active: false,
            trigger_style: false,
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

    /// Marks the link as the current page.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Styles the link like a trigger, for a link in the row of the menu.
    pub fn trigger_style(mut self, trigger_style: bool) -> Self {
        self.trigger_style = trigger_style;
        self
    }

    /// Sets the handler called when the link is clicked.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for NavigationMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| MenuState::new());
        let shown = shown(state.read(cx).phase());
        let theme = cx.theme().clone();
        let mut row = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .items_center()
            .justify_center();
        row.style().refine(&self.style);
        let mut cells = Vec::with_capacity(self.items.len());
        let mut content = None;
        for (ix, item) in self.items.into_iter().enumerate() {
            let trigger = TriggerContext {
                menu: &self.id,
                item: ix,
                open: shown == Some(ix),
                state: &state,
            };
            let (cell, children) = item.render(trigger, &theme, cx);
            if trigger.open {
                content = children.map(|children| (ix, children));
            }
            cells.push(cell);
        }
        let popup = content.map(|(ix, children)| {
            Content {
                menu: &self.id,
                align: self.align,
                item: ix,
                state: &state,
            }
            .render(children, &theme, window, cx)
        });
        row.children(cells)
            .child(row_probe(&state, cx))
            .children(popup)
    }
}

/// What the trigger of one item needs to know about its menu.
#[derive(Clone, Copy)]
struct TriggerContext<'a> {
    menu: &'a ElementId,
    item: usize,
    open: bool,
    state: &'a Entity<MenuState>,
}

impl NavigationMenuItem {
    /// The box of the item in the row, and the children to show as content when the item has
    /// a trigger.
    fn render(
        self,
        trigger: TriggerContext,
        theme: &Theme,
        cx: &App,
    ) -> (AnyElement, Option<Vec<AnyElement>>) {
        let mut cell = div().relative().flex();
        cell.style().refine(&self.style);
        match self.trigger {
            Some(label) => {
                let element = trigger_element(trigger, label, theme).child(trigger_probe(
                    trigger.state,
                    trigger.item,
                    cx,
                ));
                let element = interactive(element, trigger, self.disabled, theme);
                (cell.child(element).into_any_element(), Some(self.children))
            }
            None => (cell.children(self.children).into_any_element(), None),
        }
    }
}

/// The content of the open item, above the page below its trigger.
struct Content<'a> {
    menu: &'a ElementId,
    align: NavigationMenuAlign,
    item: usize,
    state: &'a Entity<MenuState>,
}

impl Content<'_> {
    /// The content at its place once its trigger and its size are measured, and invisible
    /// until then.
    fn render(
        self,
        children: Vec<AnyElement>,
        theme: &Theme,
        window: &mut Window,
        cx: &App,
    ) -> AnyElement {
        let menu = self.state.read(cx);
        let trigger = menu.trigger_bounds.borrow().get(&self.item).copied();
        let measured = menu.content_size.get();
        let position = trigger
            .zip(measured)
            .map(|(trigger, size)| origin(self.align, trigger, size.width));
        let wrapper = self
            .wrapper()
            .child(panel(self.menu, children, theme))
            .child(content_probe(self.state, cx));
        let wrapper = match position {
            Some(_) => wrapper.into_any_element(),
            None => {
                window.request_animation_frame();
                div().opacity(0.).child(wrapper).into_any_element()
            }
        };
        let fallback = trigger.map(|trigger| origin(self.align, trigger, px(0.)));
        above_page(position.or(fallback).unwrap_or_default(), wrapper)
    }

    /// The 8px bridge and the panel: hovering them keeps the content open, a mouse down
    /// outside them and the row closes it, and the page below gets no pointer.
    fn wrapper(&self) -> Stateful<Div> {
        let (hover, outside) = (self.state.clone(), self.state.clone());
        let row = self.state.clone();
        div()
            .id(ElementId::NamedChild(
                Box::new(self.menu.clone()),
                "content".into(),
            ))
            .relative()
            .pt(px(8.))
            .occlude()
            .on_hover(move |hovered, window, cx| hover_content(&hover, *hovered, window, cx))
            .on_mouse_down_out(move |event, window, cx| {
                let inside_row = row
                    .read(cx)
                    .row_bounds
                    .get()
                    .is_some_and(|bounds| bounds.contains(&event.position));
                if !inside_row {
                    dismiss(&outside, window, cx);
                }
            })
    }
}

impl RenderOnce for NavigationMenuLink {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = background(self.active, theme);
        let link = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .p_2()
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .bg(colors.base)
            .hover(move |style| style.bg(colors.hover));
        let mut link = link_shape(link, self.trigger_style, theme);
        link.style().refine(&self.style);
        link.when_some(self.on_click, |link, handler| link.on_click(handler))
            .children(self.children)
    }
}

/// The background of a trigger or a link, at rest and under the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Background {
    base: Hsla,
    hover: Hsla,
}

/// Transparent and `muted` on hover; `muted` at 50% while `selected` (the trigger of the
/// shown item, an active link).
fn background(selected: bool, theme: &Theme) -> Background {
    Background {
        base: if selected {
            theme.muted.opacity(0.5)
        } else {
            transparent_black()
        },
        hover: theme.muted,
    }
}

/// The chevron of a trigger: it points down while the content is hidden and up while it is
/// shown.
fn chevron(open: bool) -> IconName {
    if open {
        IconName::ChevronUp
    } else {
        IconName::ChevronDown
    }
}

fn trigger_element(trigger: TriggerContext, label: AnyElement, theme: &Theme) -> Stateful<Div> {
    div()
        .id(ElementId::NamedChild(
            Box::new(trigger.menu.clone()),
            format!("trigger-{}", trigger.item).into(),
        ))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .h(px(36.))
        .px_2p5()
        .py_1p5()
        .rounded(theme.radius_lg)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .bg(background(trigger.open, theme).base)
        .child(label)
        .child(
            Icon::new(chevron(trigger.open))
                .size(px(12.))
                .ml_1()
                .relative()
                .top(px(1.)),
        )
}

/// A disabled trigger is dimmed and takes no pointer; an enabled one opens on hover and on
/// click.
fn interactive(
    element: Stateful<Div>,
    trigger: TriggerContext,
    disabled: bool,
    theme: &Theme,
) -> Stateful<Div> {
    if disabled {
        return element.opacity(0.5);
    }
    let hover = background(trigger.open, theme).hover;
    let (hovered, clicked) = (trigger.state.clone(), trigger.state.clone());
    let item = trigger.item;
    element
        .hover(move |style| style.bg(hover))
        .on_hover(move |over, window, cx| hover_trigger(&hovered, item, *over, window, cx))
        .on_click(move |_, window, cx| click(&clicked, item, window, cx))
}

/// A link in the content has the content radius; one with the trigger style looks like a
/// trigger.
fn link_shape(link: Stateful<Div>, trigger_style: bool, theme: &Theme) -> Stateful<Div> {
    if trigger_style {
        link.flex_none()
            .justify_center()
            .whitespace_nowrap()
            .h(px(36.))
            .rounded(theme.radius_lg)
            .font_weight(FontWeight::MEDIUM)
    } else {
        link.rounded(theme.radius_md)
    }
}

/// The popover panel around the children of the open item.
fn panel(menu: &ElementId, children: Vec<AnyElement>, theme: &Theme) -> Stateful<Div> {
    div()
        .id(ElementId::NamedChild(
            Box::new(menu.clone()),
            "panel".into(),
        ))
        .flex()
        .flex_col()
        .p_1()
        .rounded(theme.radius_lg)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .shadow(popup_shadow(theme))
        .children(children)
}

/// The top left corner of the content: below the trigger, with the edges of `align` lined
/// up. The content adds the 8px gap itself.
fn origin(
    align: NavigationMenuAlign,
    trigger: Bounds<Pixels>,
    content_width: Pixels,
) -> Point<Pixels> {
    let x = match align {
        NavigationMenuAlign::Start => trigger.left(),
        NavigationMenuAlign::Center => trigger.center().x - content_width / 2.,
        NavigationMenuAlign::End => trigger.right() - content_width,
    };
    point(x, trigger.bottom())
}

/// Draws the content above the rest of the window at `position`, kept 5px inside the window
/// like Base UI's `collisionPadding`.
fn above_page(position: Point<Pixels>, content: AnyElement) -> AnyElement {
    top_layer(
        anchored()
            .position(position)
            .snap_to_window_with_margin(px(5.))
            .child(content),
    )
    .with_priority(1)
    .into_any_element()
}

/// The `ring-1 ring-foreground/10` ring and the `shadow` shadow of the panel.
fn popup_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: theme.foreground.opacity(0.1),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(1.)),
            blur_radius: px(3.),
            spread_radius: px(0.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(-1.),
        },
    ]
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn setters_store_values() {
        let menu = NavigationMenu::new()
            .id("nav")
            .align(NavigationMenuAlign::End)
            .child(NavigationMenuItem::new())
            .children([NavigationMenuItem::new()]);
        assert_eq!(menu.id, ElementId::Name("nav".into()));
        assert_eq!(menu.align, NavigationMenuAlign::End);
        assert_eq!(menu.items.len(), 2);

        let item = NavigationMenuItem::new()
            .trigger("Getting started")
            .disabled(true)
            .child("Content");
        assert!(item.trigger.is_some());
        assert!(item.disabled);
        assert_eq!(item.children.len(), 1);

        let link = NavigationMenuLink::new()
            .id("docs")
            .active(true)
            .trigger_style(true)
            .on_click(|_, _, _| {})
            .child("Docs");
        assert_eq!(link.id, ElementId::Name("docs".into()));
        assert!(link.active);
        assert!(link.trigger_style);
        assert!(link.on_click.is_some());
        assert_eq!(link.children.len(), 1);
    }

    #[test]
    fn ids_default_to_call_site() {
        assert_ne!(NavigationMenu::new().id, NavigationMenu::new().id);
        assert_ne!(NavigationMenuLink::new().id, NavigationMenuLink::new().id);
    }

    #[test]
    fn align_defaults_to_start() {
        assert_eq!(NavigationMenu::new().align, NavigationMenuAlign::Start);
        let item = NavigationMenuItem::new();
        assert!(item.trigger.is_none());
        assert!(!item.disabled);
        let link = NavigationMenuLink::new();
        assert!(!link.active);
        assert!(!link.trigger_style);
        assert!(link.on_click.is_none());
    }

    #[test]
    fn backgrounds_use_muted_tokens() {
        let theme = Theme::light();
        assert_eq!(
            background(false, &theme),
            Background {
                base: transparent_black(),
                hover: theme.muted,
            }
        );
        assert_eq!(
            background(true, &theme),
            Background {
                base: theme.muted.opacity(0.5),
                hover: theme.muted,
            }
        );
    }

    #[test]
    fn chevron_points_up_while_open() {
        assert_eq!(chevron(false), IconName::ChevronDown);
        assert_eq!(chevron(true), IconName::ChevronUp);
    }

    #[test]
    fn popup_shadow_is_ring_and_shadow() {
        let theme = Theme::light();
        let values: Vec<_> = popup_shadow(&theme)
            .iter()
            .map(|shadow| {
                (
                    shadow.color,
                    shadow.offset,
                    shadow.blur_radius,
                    shadow.spread_radius,
                )
            })
            .collect();
        assert_eq!(
            values,
            vec![
                (
                    theme.foreground.opacity(0.1),
                    point(px(0.), px(0.)),
                    px(0.),
                    px(1.)
                ),
                (black().opacity(0.1), point(px(0.), px(1.)), px(3.), px(0.)),
                (black().opacity(0.1), point(px(0.), px(1.)), px(2.), px(-1.)),
            ]
        );
    }

    #[test]
    fn origin_follows_align() {
        let trigger = Bounds::new(point(px(200.), px(10.)), size(px(100.), px(36.)));
        let cases = [
            (NavigationMenuAlign::Start, px(200.)),
            (NavigationMenuAlign::Center, px(100.)),
            (NavigationMenuAlign::End, px(0.)),
        ];
        for (align, x) in cases {
            assert_eq!(
                origin(align, trigger, px(300.)),
                point(x, px(46.)),
                "{align:?}"
            );
        }
    }
}
