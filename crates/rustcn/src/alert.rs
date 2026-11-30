//! shadcn `<Alert>`.

use gpui::{AnyElement, App, FontWeight, StyleRefinement, Window, div, prelude::*, px};

use crate::theme::ActiveTheme;

/// Visual style of an [`Alert`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

/// A callout with an optional title, description and extra children.
#[derive(IntoElement, Default)]
pub struct Alert {
    variant: AlertVariant,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Alert);
impl_parent_element!(Alert);

impl Alert {
    /// Creates an empty default alert.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the title slot.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Sets the description slot.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (border, foreground) = match self.variant {
            AlertVariant::Default => (theme.border, theme.foreground),
            AlertVariant::Destructive => (theme.destructive, theme.destructive),
        };
        let mut root = div()
            .flex()
            .flex_col()
            .gap_1()
            .w_full()
            .p_4()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(border)
            .bg(theme.background)
            .text_color(foreground);
        root.style().refine(&self.style);
        root.children(
            self.title
                .map(|title| div().font_weight(FontWeight::MEDIUM).child(title)),
        )
        .children(self.description.map(|description| {
            div()
                .text_size(theme.text_sm)
                .line_height(px(20.))
                .child(description)
        }))
        .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let alert = Alert::new()
            .variant(AlertVariant::Destructive)
            .title("Error")
            .description("Something failed")
            .child("details");
        assert_eq!(alert.variant, AlertVariant::Destructive);
        assert!(alert.title.is_some());
        assert!(alert.description.is_some());
        assert_eq!(alert.children.len(), 1);
    }
}
