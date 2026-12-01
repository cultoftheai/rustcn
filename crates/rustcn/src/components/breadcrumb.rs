//! shadcn `<Breadcrumb>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::{
    icon::{Icon, IconName},
    theme::ActiveTheme,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The path to the current resource: a row of [`BreadcrumbItem`]s and
/// [`BreadcrumbSeparator`]s in muted text, which wraps when it is too narrow.
#[derive(IntoElement, Default)]
pub struct Breadcrumb {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// One step of a [`Breadcrumb`]: it holds a [`BreadcrumbLink`], a [`BreadcrumbPage`] or a
/// [`BreadcrumbEllipsis`].
#[derive(IntoElement, Default)]
pub struct BreadcrumbItem {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A clickable step of a [`Breadcrumb`]. It turns to the foreground color on hover.
/// Its id defaults to the call site of [`BreadcrumbLink::new`].
#[derive(IntoElement)]
pub struct BreadcrumbLink {
    id: ElementId,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The current page: the last step of a [`Breadcrumb`], in the foreground color.
#[derive(IntoElement, Default)]
pub struct BreadcrumbPage {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The mark between two [`BreadcrumbItem`]s: a chevron pointing right, or its children.
#[derive(IntoElement, Default)]
pub struct BreadcrumbSeparator {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A horizontal ellipsis that stands for a collapsed part of a [`Breadcrumb`].
#[derive(IntoElement, Default)]
pub struct BreadcrumbEllipsis {
    style: StyleRefinement,
}

impl_styled!(
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbPage,
    BreadcrumbSeparator,
    BreadcrumbEllipsis
);
impl_parent_element!(
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbPage,
    BreadcrumbSeparator
);

impl Default for BreadcrumbLink {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumb {
    /// Creates an empty breadcrumb.
    pub fn new() -> Self {
        Self::default()
    }
}

impl BreadcrumbItem {
    /// Creates an empty item.
    pub fn new() -> Self {
        Self::default()
    }
}

impl BreadcrumbLink {
    /// Creates a link without a click handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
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

    /// Sets the click handler, which navigates to the resource of the link.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl BreadcrumbPage {
    /// Creates an empty current page.
    pub fn new() -> Self {
        Self::default()
    }
}

impl BreadcrumbSeparator {
    /// Creates a separator that shows a chevron pointing right.
    pub fn new() -> Self {
        Self::default()
    }
}

impl BreadcrumbEllipsis {
    /// Creates an ellipsis.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1p5()
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .text_color(theme.muted_foreground);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for BreadcrumbItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().items_center().gap_1();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for BreadcrumbLink {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = cx.theme().foreground;
        let mut root = div()
            .id(self.id)
            .cursor_pointer()
            .hover(move |style| style.text_color(foreground))
            .when_some(self.on_click, |link, handler| link.on_click(handler));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for BreadcrumbPage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .text_color(cx.theme().foreground)
            .font_weight(FontWeight::NORMAL);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for BreadcrumbSeparator {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().items_center();
        root.style().refine(&self.style);
        if self.children.is_empty() {
            root.child(chevron())
        } else {
            root.children(self.children)
        }
    }
}

impl RenderOnce for BreadcrumbEllipsis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().items_center().justify_center().size_5();
        root.style().refine(&self.style);
        root.child(Icon::new(IconName::Ellipsis))
    }
}

/// The default separator: a 14px chevron pointing right.
fn chevron() -> Icon {
    Icon::new(IconName::ChevronRight).size(px(14.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_id_defaults_to_call_site() {
        let first = BreadcrumbLink::new();
        let second = BreadcrumbLink::new();
        assert_ne!(first.id, second.id);
        assert_eq!(
            BreadcrumbLink::new().id("home").id,
            ElementId::Name("home".into())
        );
    }

    #[test]
    fn setters_store_values() {
        let breadcrumb = Breadcrumb::new()
            .child(BreadcrumbItem::new())
            .child(BreadcrumbSeparator::new());
        let item = BreadcrumbItem::new().child(BreadcrumbEllipsis::new());
        let link = BreadcrumbLink::new().on_click(|_, _, _| {}).child("Home");
        let page = BreadcrumbPage::new().child("Breadcrumb");
        let separator = BreadcrumbSeparator::new().child("/");
        assert_eq!(breadcrumb.children.len(), 2);
        assert_eq!(item.children.len(), 1);
        assert!(link.on_click.is_some());
        assert_eq!(link.children.len(), 1);
        assert_eq!(page.children.len(), 1);
        assert_eq!(separator.children.len(), 1);
    }
}
