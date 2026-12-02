//! shadcn `<Pagination>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, SharedString, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{
    components::button::{Button, ButtonSize, ButtonVariant},
    icon::{Icon, IconName},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Page navigation: a full-width row that centers its [`PaginationContent`].
#[derive(IntoElement, Default)]
pub struct Pagination {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The row of [`PaginationItem`]s, 2px apart.
#[derive(IntoElement, Default)]
pub struct PaginationContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// One slot of a [`PaginationContent`]: it holds a [`PaginationLink`], a
/// [`PaginationPrevious`], a [`PaginationNext`] or a [`PaginationEllipsis`].
#[derive(IntoElement, Default)]
pub struct PaginationItem {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A page number: a ghost button, or an outline button when it is the active page.
/// Its id defaults to the call site of [`PaginationLink::new`].
#[derive(IntoElement)]
pub struct PaginationLink {
    id: ElementId,
    active: bool,
    size: ButtonSize,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A ghost button with a chevron pointing left and the text "Previous".
/// Its id defaults to the call site of [`PaginationPrevious::new`].
#[derive(IntoElement)]
pub struct PaginationPrevious {
    id: ElementId,
    text: SharedString,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

/// A ghost button with the text "Next" and a chevron pointing right.
/// Its id defaults to the call site of [`PaginationNext::new`].
#[derive(IntoElement)]
pub struct PaginationNext {
    id: ElementId,
    text: SharedString,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

/// A 32px square with a horizontal ellipsis, for skipped pages.
#[derive(IntoElement, Default)]
pub struct PaginationEllipsis {
    style: StyleRefinement,
}

impl_styled!(
    Pagination,
    PaginationContent,
    PaginationItem,
    PaginationLink,
    PaginationPrevious,
    PaginationNext,
    PaginationEllipsis
);
impl_parent_element!(
    Pagination,
    PaginationContent,
    PaginationItem,
    PaginationLink
);

impl Default for PaginationLink {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for PaginationPrevious {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for PaginationNext {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Pagination {
    /// Creates an empty pagination.
    pub fn new() -> Self {
        Self::default()
    }
}

impl PaginationContent {
    /// Creates an empty row of items.
    pub fn new() -> Self {
        Self::default()
    }
}

impl PaginationItem {
    /// Creates an empty item.
    pub fn new() -> Self {
        Self::default()
    }
}

impl PaginationLink {
    /// Creates an inactive icon-sized link without a click handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            active: false,
            size: ButtonSize::Icon,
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

    /// Marks the link as the current page: an outline button instead of a ghost button.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Sets the button size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the click handler, which navigates to the page of the link.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl PaginationPrevious {
    /// Creates a "Previous" button without a click handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            text: "Previous".into(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Replaces the text "Previous".
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// Sets the click handler, which navigates to the previous page.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl PaginationNext {
    /// Creates a "Next" button without a click handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            text: "Next".into(),
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Replaces the text "Next".
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// Sets the click handler, which navigates to the next page.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl PaginationEllipsis {
    /// Creates an ellipsis.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().mx_auto().flex().w_full().justify_center();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for PaginationContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().items_center().gap_0p5();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for PaginationItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for PaginationLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut button = clickable(
            Button::new()
                .id(self.id)
                .variant(link_variant(self.active))
                .size(self.size),
            self.on_click,
        );
        button.style().refine(&self.style);
        button.children(self.children)
    }
}

impl RenderOnce for PaginationPrevious {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut button = clickable(
            step_button(self.id)
                .icon_start(IconName::ChevronLeft)
                .pl(px(6.)),
            self.on_click,
        );
        button.style().refine(&self.style);
        button.child(self.text)
    }
}

impl RenderOnce for PaginationNext {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut button = clickable(
            step_button(self.id)
                .icon_end(IconName::ChevronRight)
                .pr(px(6.)),
            self.on_click,
        );
        button.style().refine(&self.style);
        button.child(self.text)
    }
}

impl RenderOnce for PaginationEllipsis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().items_center().justify_center().size_8();
        root.style().refine(&self.style);
        root.child(Icon::new(IconName::Ellipsis))
    }
}

/// The button variant of a page link: outline for the active page, ghost otherwise.
fn link_variant(active: bool) -> ButtonVariant {
    if active {
        ButtonVariant::Outline
    } else {
        ButtonVariant::Ghost
    }
}

/// The ghost, default-sized button of [`PaginationPrevious`] and [`PaginationNext`].
fn step_button(id: ElementId) -> Button {
    Button::new()
        .id(id)
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Medium)
}

fn clickable(button: Button, on_click: Option<ClickHandler>) -> Button {
    match on_click {
        Some(handler) => button.on_click(handler),
        None => button,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let link = PaginationLink::new();
        assert_eq!(link.size, ButtonSize::Icon);
        assert!(!link.active);
        assert!(link.on_click.is_none());
        assert_eq!(
            PaginationPrevious::new().text,
            SharedString::from("Previous")
        );
        assert_eq!(PaginationNext::new().text, SharedString::from("Next"));
    }

    #[test]
    fn setters_store_values() {
        let pagination = Pagination::new().child(PaginationContent::new());
        let content = PaginationContent::new()
            .child(PaginationItem::new())
            .child(PaginationItem::new());
        let item = PaginationItem::new().child(PaginationEllipsis::new());
        let link = PaginationLink::new()
            .active(true)
            .size(ButtonSize::IconSmall)
            .on_click(|_, _, _| {})
            .child("1");
        let previous = PaginationPrevious::new()
            .text("Back")
            .on_click(|_, _, _| {});
        let next = PaginationNext::new().text("Forward").on_click(|_, _, _| {});
        assert_eq!(pagination.children.len(), 1);
        assert_eq!(content.children.len(), 2);
        assert_eq!(item.children.len(), 1);
        assert!(link.active);
        assert_eq!(link.size, ButtonSize::IconSmall);
        assert!(link.on_click.is_some());
        assert_eq!(link.children.len(), 1);
        assert_eq!(previous.text, SharedString::from("Back"));
        assert!(previous.on_click.is_some());
        assert_eq!(next.text, SharedString::from("Forward"));
        assert!(next.on_click.is_some());
    }

    #[test]
    fn link_variant_is_outline_when_active() {
        assert_eq!(link_variant(true), ButtonVariant::Outline);
        assert_eq!(link_variant(false), ButtonVariant::Ghost);
    }

    #[test]
    fn ids_default_to_call_site() {
        let first = PaginationLink::new();
        let second = PaginationLink::new();
        assert_ne!(first.id, second.id);
        assert_ne!(PaginationPrevious::new().id, PaginationPrevious::new().id);
        assert_ne!(PaginationNext::new().id, PaginationNext::new().id);
        let one = ElementId::Name("one".into());
        assert_eq!(PaginationLink::new().id("one").id, one);
        assert_eq!(PaginationPrevious::new().id("one").id, one);
        assert_eq!(PaginationNext::new().id("one").id, one);
    }
}
