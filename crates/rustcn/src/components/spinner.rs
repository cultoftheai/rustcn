//! shadcn `<Spinner>`.

use std::panic::Location;

use gpui::{App, ElementId, StyleRefinement, Window, prelude::*, px, svg};

use crate::icon::IconName;

mod rotation;

/// A loading indicator: an icon that turns forever, 16px in the text color of its parent.
/// Its id defaults to the call site of [`Spinner::new`]; set [`Spinner::id`] when creating
/// spinners in a loop.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    icon: IconName,
    style: StyleRefinement,
}

impl_styled!(Spinner);

impl Default for Spinner {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// Creates a `loader-circle` spinner identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            icon: IconName::LoaderCircle,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which keys the state of the animation.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Replaces the icon that turns.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let mut icon = svg()
            .path(self.icon.path())
            .flex_none()
            .size(px(16.))
            .text_color(window.text_style().color);
        icon.style().refine(&self.style);
        rotation::spin(icon, self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let spinner = Spinner::default();
        assert_eq!(spinner.icon, IconName::LoaderCircle);
    }

    #[test]
    fn setters_store_values() {
        let spinner = Spinner::new().id("upload").icon(IconName::Loader);
        assert_eq!(spinner.id, ElementId::Name("upload".into()));
        assert_eq!(spinner.icon, IconName::Loader);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Spinner::new();
        let second = Spinner::new();
        assert_ne!(first.id, second.id);
    }
}
