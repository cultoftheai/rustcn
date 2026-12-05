//! A text link, the `<a>` of shadcn blocks: `underline-offset-4 hover:underline`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, StyleRefinement, Window, div, prelude::*,
};

use crate::{
    components::button::refine_style,
    hover::{hover_state, track_hover},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A link: text in the color of its parent, underlined while the pointer is over it. Style it
/// with `underline()` to underline it also while the pointer is not over it.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    hover_text_color: Option<Hsla>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Link);
impl_parent_element!(Link);

impl Default for Link {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Link {
    /// Creates a link identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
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

    /// Sets the text color while the pointer is over the link: `hover:text-primary`.
    pub fn hover_text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.hover_text_color = Some(color.into());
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

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = hover_state(&self.id, window, cx);
        let hovered = *state.read(cx);
        let mut root = track_hover(div().id(self.id).cursor_pointer(), state)
            .when_some(self.on_click, |root, handler| root.on_click(handler));
        refine_style(&mut root, &self.style);
        root.when(hovered, |root| root.underline())
            .when_some(
                hover_color(self.hover_text_color, hovered),
                |root, color| root.text_color(color),
            )
            .children(self.children)
    }
}

/// The text color that replaces the inherited one: the hover color while hovered.
fn hover_color(hover_text_color: Option<Hsla>, hovered: bool) -> Option<Hsla> {
    hover_text_color.filter(|_| hovered)
}

#[cfg(test)]
mod tests {
    use gpui::red;

    use super::*;

    #[test]
    fn defaults() {
        let link = Link::new();
        assert_eq!(link.hover_text_color, None);
        assert!(link.on_click.is_none());
    }

    #[test]
    fn setters_store_values() {
        let link = Link::new()
            .id("sign-up")
            .hover_text_color(red())
            .on_click(|_, _, _| {});
        assert_eq!(link.id, ElementId::from("sign-up"));
        assert_eq!(link.hover_text_color, Some(red()));
        assert!(link.on_click.is_some());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Link::new();
        let second = Link::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn hover_color_shows_only_while_hovered() {
        assert_eq!(hover_color(Some(red()), true), Some(red()));
        assert_eq!(hover_color(Some(red()), false), None);
        assert_eq!(hover_color(None, true), None);
    }
}
