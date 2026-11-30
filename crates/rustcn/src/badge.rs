//! shadcn `<Badge>`.

use gpui::{
    AnyElement, App, FontWeight, Hsla, StyleRefinement, Window, div, prelude::*, px,
    transparent_black,
};

use crate::theme::{ActiveTheme, Theme};

/// Visual style of a [`Badge`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
}

/// A small status label.
#[derive(IntoElement, Default)]
pub struct Badge {
    variant: BadgeVariant,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Badge);
impl_parent_element!(Badge);

impl Badge {
    /// Creates a primary badge.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (background, foreground, border) = colors(self.variant, theme);
        let mut root = div()
            .flex()
            .flex_none()
            .items_center()
            .px(px(10.))
            .py(px(2.))
            .rounded_full()
            .border_1()
            .border_color(border)
            .bg(background)
            .text_color(foreground)
            .text_size(theme.text_xs)
            .font_weight(FontWeight::SEMIBOLD);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

fn colors(variant: BadgeVariant, theme: &Theme) -> (Hsla, Hsla, Hsla) {
    match variant {
        BadgeVariant::Primary => (theme.primary, theme.primary_foreground, transparent_black()),
        BadgeVariant::Secondary => (
            theme.secondary,
            theme.secondary_foreground,
            transparent_black(),
        ),
        BadgeVariant::Destructive => (
            theme.destructive,
            theme.destructive_foreground,
            transparent_black(),
        ),
        BadgeVariant::Outline => (transparent_black(), theme.foreground, theme.border),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let badge = Badge::new().variant(BadgeVariant::Outline).child("New");
        assert_eq!(badge.variant, BadgeVariant::Outline);
        assert_eq!(badge.children.len(), 1);
        assert_eq!(Badge::new().variant, BadgeVariant::Primary);
    }
}
