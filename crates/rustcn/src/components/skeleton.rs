//! shadcn `<Skeleton>`.

use std::panic::Location;

use gpui::{App, Div, ElementId, StyleRefinement, Window, div, prelude::*};

use crate::theme::{ActiveTheme, Theme};

mod pulse;

/// A placeholder box in the muted color that pulses while content is loading. It has no size
/// of its own: give it one with the style attributes. Its id defaults to the call site of
/// [`Skeleton::new`]; set [`Skeleton::id`] when creating skeletons in a loop.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    style: StyleRefinement,
}

impl_styled!(Skeleton);

impl Default for Skeleton {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// Creates a skeleton identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which keys the state of the animation.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = base(cx.theme());
        root.style().refine(&self.style);
        pulse::pulse(root, self.id)
    }
}

/// The muted box with medium rounded corners, like `bg-muted rounded-md`.
fn base(theme: &Theme) -> Div {
    div().bg(theme.muted).rounded(theme.radius_md)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_uses_muted_color_and_medium_radius() {
        for theme in [Theme::light(), Theme::dark()] {
            let mut root = base(&theme);
            let style = root.style();
            assert_eq!(style.background, Some(theme.muted.into()));
            let radius = Some(theme.radius_md.into());
            let corners = &style.corner_radii;
            assert_eq!(corners.top_left, radius);
            assert_eq!(corners.top_right, radius);
            assert_eq!(corners.bottom_right, radius);
            assert_eq!(corners.bottom_left, radius);
        }
    }

    #[test]
    fn id_defaults_to_call_site_and_can_be_set() {
        let first = Skeleton::new();
        let second = Skeleton::new();
        assert_ne!(first.id, second.id);
        assert_eq!(Skeleton::new().id("row").id, ElementId::Name("row".into()));
    }
}
