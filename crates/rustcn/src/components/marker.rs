//! shadcn `<Marker>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FlexDirection, Hsla, Stateful, StyleRefinement,
    Window, div, prelude::*, px,
};

use crate::theme::{ActiveTheme, Theme};

/// Layout of a [`Marker`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerVariant {
    #[default]
    Default,
    Border,
    Separator,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// An inline status, system note, bordered row or labeled separator in a conversation.
/// Its id defaults to the call site of [`Marker::new`].
#[derive(IntoElement)]
pub struct Marker {
    id: ElementId,
    variant: MarkerVariant,
    icon: Option<AnyElement>,
    link: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Marker);
impl_parent_element!(Marker);

impl Default for Marker {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Marker {
    /// Creates an empty default marker, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: MarkerVariant::default(),
            icon: None,
            link: false,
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

    /// Sets the layout.
    pub fn variant(mut self, variant: MarkerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the icon slot, shown in a 16px box before the content.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Underlines the marker, like a link.
    pub fn link(mut self, link: bool) -> Self {
        self.link = link;
        self
    }

    /// Makes the marker clickable: a pointing hand, the foreground color on hover, and the
    /// handler on click.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Marker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let column = self.style.flex_direction == Some(FlexDirection::Column);
        let layout = content_layout(self.variant, column);
        let lines = has_lines(self.variant);
        let border = theme.border;
        let mut root = interactive(
            base(self.id, self.variant, theme),
            self.on_click,
            self.link,
            theme,
        );
        root.style().refine(&self.style);
        root.when(lines, |root| root.child(line(border).mr_1()))
            .when_some(self.icon, |root, icon| root.child(icon_slot(icon)))
            .child(content(layout, self.children))
            .when(lines, |root| root.child(line(border).ml_1()))
    }
}

/// How the content box of a marker is sized.
#[derive(Debug, PartialEq, Eq)]
enum ContentLayout {
    /// Takes the rest of the row: `flex_1().min_w_0()`.
    Fill,
    /// Its own width, centered between the separator lines: `flex_none().text_center()`.
    Label,
    /// Its own width, in a column: `min_w_0()`.
    Stacked,
}

/// The content layout of a variant, in a row or in a column.
fn content_layout(variant: MarkerVariant, column: bool) -> ContentLayout {
    match (variant, column) {
        (MarkerVariant::Separator, _) => ContentLayout::Label,
        (_, true) => ContentLayout::Stacked,
        (_, false) => ContentLayout::Fill,
    }
}

/// Whether the variant draws a divider line on each side of the content.
fn has_lines(variant: MarkerVariant) -> bool {
    variant == MarkerVariant::Separator
}

/// The text color under the mouse: the foreground color for a clickable marker, none otherwise.
fn hover_color(clickable: bool, theme: &Theme) -> Option<Hsla> {
    clickable.then_some(theme.foreground)
}

/// The row of a marker: muted 14px text, and the bottom border of the border variant.
fn base(id: ElementId, variant: MarkerVariant, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .w_full()
        .items_center()
        .gap_2()
        .min_h_4()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .text_color(theme.muted_foreground)
        .when(variant == MarkerVariant::Border, |root| {
            root.border_b_1().border_color(theme.border).pb_2()
        })
}

/// The pointer, hover color and click handler of a clickable marker, and the underline of a link.
fn interactive(
    root: Stateful<Div>,
    on_click: Option<ClickHandler>,
    link: bool,
    theme: &Theme,
) -> Stateful<Div> {
    root.when(link, |root| root.underline())
        .when_some(hover_color(on_click.is_some(), theme), |root, color| {
            root.cursor_pointer()
                .hover(move |style| style.text_color(color))
        })
        .when_some(on_click, |root, handler| root.on_click(handler))
}

/// A 1px divider line of the separator variant, filling the free space.
fn line(color: Hsla) -> Div {
    div().h(px(1.)).flex_1().min_w_0().bg(color)
}

/// The 16px box of the icon.
fn icon_slot(icon: AnyElement) -> Div {
    div()
        .flex_none()
        .size_4()
        .flex()
        .items_center()
        .justify_center()
        .child(icon)
}

/// The box of the children, sized by its layout.
fn content(layout: ContentLayout, children: Vec<AnyElement>) -> Div {
    let content = div();
    match layout {
        ContentLayout::Fill => content.flex_1().min_w_0(),
        ContentLayout::Label => content.flex_none().text_center(),
        ContentLayout::Stacked => content.min_w_0(),
    }
    .children(children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let marker = Marker::default();
        assert_eq!(marker.variant, MarkerVariant::Default);
        assert!(marker.icon.is_none());
        assert!(!marker.link);
        assert!(marker.on_click.is_none());
        assert!(marker.children.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let marker = Marker::new()
            .id("revert")
            .variant(MarkerVariant::Border)
            .icon("i")
            .link(true)
            .on_click(|_, _, _| {})
            .child("Revert this change");
        assert_eq!(marker.id, ElementId::Name("revert".into()));
        assert_eq!(marker.variant, MarkerVariant::Border);
        assert!(marker.icon.is_some());
        assert!(marker.link);
        assert!(marker.on_click.is_some());
        assert_eq!(marker.children.len(), 1);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Marker::new();
        let second = Marker::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn only_separator_has_lines() {
        assert!(!has_lines(MarkerVariant::Default));
        assert!(!has_lines(MarkerVariant::Border));
        assert!(has_lines(MarkerVariant::Separator));
    }

    #[test]
    fn content_layout_follows_variant_and_direction() {
        let cases = [
            (MarkerVariant::Default, false, ContentLayout::Fill),
            (MarkerVariant::Border, false, ContentLayout::Fill),
            (MarkerVariant::Separator, false, ContentLayout::Label),
            (MarkerVariant::Separator, true, ContentLayout::Label),
            (MarkerVariant::Default, true, ContentLayout::Stacked),
        ];
        for (variant, column, expected) in cases {
            assert_eq!(
                content_layout(variant, column),
                expected,
                "{variant:?} {column}"
            );
        }
    }

    #[test]
    fn hover_color_only_when_clickable() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(hover_color(false, &theme), None);
            assert_eq!(hover_color(true, &theme), Some(theme.foreground));
        }
    }
}
