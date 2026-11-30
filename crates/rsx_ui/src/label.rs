//! shadcn `<Label>`.

use gpui::{AnyElement, App, FontWeight, StyleRefinement, Window, div, prelude::*, relative};

use crate::theme::ActiveTheme;

/// A short caption for a form control.
#[derive(IntoElement, Default)]
pub struct Label {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Label);
impl_parent_element!(Label);

impl Label {
    /// Creates an empty label.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .text_size(cx.theme().text_sm)
            .font_weight(FontWeight::MEDIUM)
            .line_height(relative(1.));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_children() {
        assert_eq!(Label::new().child("Email").children.len(), 1);
    }
}
