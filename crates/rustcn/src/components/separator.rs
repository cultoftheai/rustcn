//! shadcn `<Separator>`.

use gpui::{AlignSelf, App, Div, StyleRefinement, Window, div, prelude::*, px};

use crate::theme::{ActiveTheme, Theme};

/// Direction of a [`Separator`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// A 1px line in the border color that separates content.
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

    /// Sets the direction of the line.
    pub fn orientation(mut self, orientation: SeparatorOrientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_length = self.style.size.height.is_some();
        let mut root = oriented(base(cx.theme()), self.orientation, has_length);
        root.style().refine(&self.style);
        root
    }
}

/// The line: a box that does not shrink, filled with the border color.
fn base(theme: &Theme) -> Div {
    div().flex_none().bg(theme.border)
}

/// Sets the 1px thickness and the full length of an orientation. A vertical line stretches to
/// the height of its row, unless `has_length` says it has a height of its own: then it follows
/// the row's alignment, so `h_4` in an `items_center` row is centered, not pinned to the top.
fn oriented(root: Div, orientation: SeparatorOrientation, has_length: bool) -> Div {
    match orientation {
        SeparatorOrientation::Horizontal => root.h(px(1.)).w_full(),
        SeparatorOrientation::Vertical => {
            let mut root = root.w(px(1.));
            if !has_length {
                root.style().align_self = Some(AlignSelf::Stretch);
            }
            root
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::relative;

    use super::*;

    #[test]
    fn defaults() {
        assert_eq!(
            Separator::new().orientation,
            SeparatorOrientation::Horizontal
        );
        assert_eq!(
            Separator::default().orientation,
            SeparatorOrientation::Horizontal
        );
    }

    #[test]
    fn setters_store_values() {
        let separator = Separator::new().orientation(SeparatorOrientation::Vertical);
        assert_eq!(separator.orientation, SeparatorOrientation::Vertical);
    }

    #[test]
    fn horizontal_separator_fills_width() {
        let mut root = oriented(div(), SeparatorOrientation::Horizontal, false);
        assert_eq!(root.style().size.height, Some(px(1.).into()));
        assert_eq!(root.style().size.width, Some(relative(1.).into()));
    }

    #[test]
    fn vertical_separator_stretches() {
        let mut root = oriented(div(), SeparatorOrientation::Vertical, false);
        assert_eq!(root.style().align_self, Some(AlignSelf::Stretch));
        assert_eq!(root.style().size.width, Some(px(1.).into()));
        assert_eq!(root.style().size.height, None);
    }

    #[test]
    fn vertical_separator_with_a_height_follows_the_row_alignment() {
        let mut root = oriented(div(), SeparatorOrientation::Vertical, true);
        assert_eq!(root.style().align_self, None);
        assert_eq!(root.style().size.width, Some(px(1.).into()));
    }

    #[test]
    fn base_uses_border_color_and_does_not_shrink() {
        for theme in [Theme::light(), Theme::dark()] {
            let mut root = base(&theme);
            assert_eq!(root.style().background, Some(theme.border.into()));
            assert_eq!(root.style().flex_shrink, Some(0.));
        }
    }
}
