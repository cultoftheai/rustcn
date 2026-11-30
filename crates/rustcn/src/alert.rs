//! shadcn `<Alert>`.

use gpui::{AnyElement, App, FontWeight, Hsla, StyleRefinement, Window, div, prelude::*, px};

use crate::theme::{ActiveTheme, Theme};

/// Visual style of an [`Alert`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

/// A callout with an optional title, description, action and extra children.
#[derive(IntoElement, Default)]
pub struct Alert {
    variant: AlertVariant,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    action: Option<AnyElement>,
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

    /// Sets the action slot, pinned to the top right corner.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = colors(self.variant, theme);
        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .gap_0p5()
            .w_full()
            .px_2p5()
            .py_2()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .bg(colors.background)
            .text_color(colors.foreground)
            .text_size(theme.text_sm)
            .when(self.action.is_some(), |root| root.pr(px(72.)));
        root.style().refine(&self.style);
        root.children(
            self.title
                .map(|title| div().font_weight(FontWeight::MEDIUM).child(title)),
        )
        .children(self.description.map(|description| {
            div()
                .text_color(colors.description)
                .text_size(theme.text_sm)
                .line_height(px(20.))
                .child(description)
        }))
        .children(self.children)
        .children(
            self.action
                .map(|action| div().absolute().top_2().right_2().child(action)),
        )
    }
}

/// Colors of an alert variant.
struct AlertColors {
    background: Hsla,
    foreground: Hsla,
    description: Hsla,
}

/// Returns the background, title and description colors of a variant.
fn colors(variant: AlertVariant, theme: &Theme) -> AlertColors {
    match variant {
        AlertVariant::Default => AlertColors {
            background: theme.card,
            foreground: theme.card_foreground,
            description: theme.muted_foreground,
        },
        AlertVariant::Destructive => AlertColors {
            background: theme.card,
            foreground: theme.destructive,
            description: theme.destructive.opacity(0.9),
        },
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
            .action("Retry")
            .child("details");
        assert_eq!(alert.variant, AlertVariant::Destructive);
        assert!(alert.title.is_some());
        assert!(alert.description.is_some());
        assert!(alert.action.is_some());
        assert_eq!(alert.children.len(), 1);
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let theme = Theme::light();
        let cases = [
            (
                AlertVariant::Default,
                theme.card,
                theme.card_foreground,
                theme.muted_foreground,
            ),
            (
                AlertVariant::Destructive,
                theme.card,
                theme.destructive,
                theme.destructive.opacity(0.9),
            ),
        ];
        for (variant, background, foreground, description) in cases {
            let actual = colors(variant, &theme);
            assert_eq!(
                (actual.background, actual.foreground, actual.description),
                (background, foreground, description),
                "{variant:?}"
            );
        }
    }
}
