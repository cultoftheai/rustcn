//! shadcn `<Alert>`.

use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, Refineable, StyleRefinement, Window, div, prelude::*,
    px,
};

use crate::theme::{ActiveTheme, Theme};

/// Visual style of an [`Alert`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

/// A callout with an optional icon, title, description, action and extra children.
#[derive(IntoElement, Default)]
pub struct Alert {
    variant: AlertVariant,
    icon: Option<AnyElement>,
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

    /// Sets the icon slot, shown left of the text.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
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
        let frame = frame(theme, &colors, self.action.is_some());
        let texts = texts(self.title, self.description, self.children, theme, &colors);
        let mut root = match self.icon {
            Some(icon) => frame
                .flex_row()
                .items_start()
                .gap_2()
                .child(icon_column(icon))
                .child(text_column(texts)),
            None => frame.flex_col().gap_0p5().children(texts),
        };
        refine_style(&mut root, &self.style);
        root.children(
            self.action
                .map(|action| div().absolute().top_2().right_2().child(action)),
        )
    }
}

/// Applies the user style after the base styles. GPUI replaces the whole text style of an
/// element on refine, so a user `text_color` would drop the alert text size: the user text
/// properties are merged into the base ones instead.
fn refine_style(root: &mut Div, style: &StyleRefinement) {
    let mut text = root.style().text.clone().unwrap_or_default();
    if let Some(user_text) = &style.text {
        text.refine(user_text);
    }
    root.style().refine(style);
    root.style().text = Some(text);
}

/// The box of an alert: border, colors and padding. The layout is set by the caller.
fn frame(theme: &Theme, colors: &AlertColors, has_action: bool) -> Div {
    div()
        .relative()
        .flex()
        .w_full()
        .px_2p5()
        .py_2()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(theme.border)
        .bg(colors.background)
        .text_color(colors.foreground)
        .text_size(theme.text_sm)
        .when(has_action, |root| root.pr(px(72.)))
}

/// The title, description and children, in that order.
fn texts(
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    children: Vec<AnyElement>,
    theme: &Theme,
    colors: &AlertColors,
) -> Vec<AnyElement> {
    title
        .map(|title| {
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(title)
                .into_any_element()
        })
        .into_iter()
        .chain(description.map(|description| {
            div()
                .text_color(colors.description)
                .text_size(theme.text_sm)
                .line_height(px(20.))
                .child(description)
                .into_any_element()
        }))
        .chain(children)
        .collect()
}

/// The icon column. It sits 2px lower so the icon centers on the first line.
fn icon_column(icon: AnyElement) -> Div {
    div().flex_none().pt(px(2.)).child(icon)
}

/// The column of text, beside the icon column.
fn text_column(texts: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .flex_1()
        .min_w_0()
        .children(texts)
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
            .icon("i")
            .action("Retry")
            .child("details");
        assert_eq!(alert.variant, AlertVariant::Destructive);
        assert!(alert.icon.is_some());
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
