//! shadcn `<Kbd>` and `<KbdGroup>`.

use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, Pixels, StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    components::input_group::{AddonChild, report},
    theme::{ActiveTheme, Theme, ThemeMode},
};

/// A keyboard key: a small muted box with the label of the key. The children are the content
/// of the key, and the style attributes style the key.
#[derive(IntoElement, Default)]
pub struct Kbd {
    in_tooltip: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Kbd);
impl_parent_element!(Kbd);

impl Kbd {
    /// Creates an empty key.
    pub fn new() -> Self {
        Self::default()
    }

    /// Uses the colors of a key inside the content of a Tooltip.
    pub fn in_tooltip(mut self, in_tooltip: bool) -> Self {
        self.in_tooltip = in_tooltip;
        self
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let in_addon = report(cx, AddonChild::Kbd);
        let theme = cx.theme();
        let mut root = key(colors(self.in_tooltip, theme), theme).rounded(radius(in_addon, theme));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// A row of keys and text, 4px apart, in the mono font of the `kbd` element. The children are
/// the keys, and the style attributes style the group.
#[derive(IntoElement, Default)]
pub struct KbdGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(KbdGroup);
impl_parent_element!(KbdGroup);

impl KbdGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for KbdGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .font_family(cx.theme().font_mono.clone());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// The background and text colors of a key.
#[derive(Debug, PartialEq)]
struct KbdColors {
    background: Hsla,
    foreground: Hsla,
}

/// Muted colors, or translucent background colors inside the dark popup of a tooltip.
fn colors(in_tooltip: bool, theme: &Theme) -> KbdColors {
    if !in_tooltip {
        return KbdColors {
            background: theme.muted,
            foreground: theme.muted_foreground,
        };
    }
    let tint = if theme.mode() == ThemeMode::Dark {
        0.1
    } else {
        0.2
    };
    KbdColors {
        background: theme.background.opacity(tint),
        foreground: theme.background,
    }
}

/// The corner radius of a key: 5px inside an `InputGroupAddon`, else `theme.radius_sm`.
fn radius(in_addon: bool, theme: &Theme) -> Pixels {
    if in_addon {
        theme.radius_lg - px(5.)
    } else {
        theme.radius_sm
    }
}

/// The key box: at least a 20px square, with 12px medium sans text and 4px side padding.
fn key(colors: KbdColors, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .h(px(20.))
        .min_w(px(20.))
        .gap_1()
        .px_1()
        .font_family(theme.font_sans.clone())
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .bg(colors.background)
        .text_color(colors.foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let kbd = Kbd::new();
        assert!(!kbd.in_tooltip);
        assert!(kbd.children.is_empty());
        assert!(KbdGroup::new().children.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let kbd = Kbd::new().in_tooltip(true).child("S");
        assert!(kbd.in_tooltip);
        assert_eq!(kbd.children.len(), 1);
        let group = KbdGroup::new().child(Kbd::new()).child("+");
        assert_eq!(group.children.len(), 2);
    }

    #[test]
    fn key_radius_is_5px_inside_an_addon() {
        let theme = Theme::light();
        assert_eq!(radius(true, &theme), px(5.));
        assert_eq!(radius(false, &theme), theme.radius_sm);
    }

    #[test]
    fn colors_use_theme_tokens() {
        let light = Theme::light();
        let dark = Theme::dark();
        let cases = [
            (&light, false, light.muted, light.muted_foreground),
            (&dark, false, dark.muted, dark.muted_foreground),
            (
                &light,
                true,
                light.background.opacity(0.2),
                light.background,
            ),
            (&dark, true, dark.background.opacity(0.1), dark.background),
        ];
        for (theme, in_tooltip, background, foreground) in cases {
            assert_eq!(
                colors(in_tooltip, theme),
                KbdColors {
                    background,
                    foreground
                },
                "in_tooltip {in_tooltip} {:?}",
                theme.mode()
            );
        }
    }
}
