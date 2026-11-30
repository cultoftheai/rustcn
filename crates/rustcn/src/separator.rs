//! shadcn `<Separator>`.

use gpui::{App, StyleRefinement, Window, div, prelude::*, px};

use crate::theme::ActiveTheme;

/// Direction of a [`Separator`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// A one-pixel dividing line.
#[derive(IntoElement, Default)]
pub struct Separator {
    orientation: SeparatorOrientation,
    style: StyleRefinement,
}

impl_styled!(Separator);

impl Separator {
    /// Creates a horizontal separator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the direction.
    pub fn orientation(mut self, orientation: SeparatorOrientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = div().flex_shrink_0().bg(cx.theme().border);
        let mut root = match self.orientation {
            SeparatorOrientation::Horizontal => line.h(px(1.)).w_full(),
            SeparatorOrientation::Vertical => line.w(px(1.)).h_full(),
        };
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_is_stored() {
        assert_eq!(
            Separator::new().orientation,
            SeparatorOrientation::Horizontal
        );
        let separator = Separator::new().orientation(SeparatorOrientation::Vertical);
        assert_eq!(separator.orientation, SeparatorOrientation::Vertical);
    }
}
