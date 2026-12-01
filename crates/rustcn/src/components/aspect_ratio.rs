//! shadcn `<AspectRatio>`.

use gpui::{AnyElement, App, StyleRefinement, Window, div, prelude::*};

/// A box whose height follows its width and a ratio.
#[derive(IntoElement)]
pub struct AspectRatio {
    ratio: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(AspectRatio);
impl_parent_element!(AspectRatio);

impl Default for AspectRatio {
    fn default() -> Self {
        Self {
            ratio: 1.,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl AspectRatio {
    /// Creates a square box (ratio 1.0).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the ratio of the width to the height: `16. / 9.` is a landscape box, `9. / 16.` a
    /// portrait one.
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }
}

impl RenderOnce for AspectRatio {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().relative();
        root.style().aspect_ratio = Some(self.ratio);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_is_square_and_ratio_setter_stores_value() {
        assert_eq!(AspectRatio::new().ratio, 1.);
        assert_eq!(AspectRatio::new().ratio(16. / 9.).ratio, 16. / 9.);
        assert_eq!(AspectRatio::new().child("a").children.len(), 1);
    }
}
