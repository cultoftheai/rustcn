//! shadcn `Typography`: the text styles of the typography page.

use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, Pixels, Refineable, StyleRefinement, Window, div,
    prelude::*, px,
};

use crate::theme::{ActiveTheme, Theme};

/// Text style of a [`Typography`], one per element of the shadcn typography page.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypographyVariant {
    H1,
    H2,
    H3,
    H4,
    #[default]
    P,
    Blockquote,
    Lead,
    Large,
    Small,
    Muted,
    InlineCode,
}

/// A block of text in the style of its variant. It sets no margin and no width: the caller
/// adds them with the style attributes (`mt_6`, `w_full`).
#[derive(IntoElement, Default)]
pub struct Typography {
    variant: TypographyVariant,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Typography);
impl_parent_element!(Typography);

impl Typography {
    /// Creates an empty paragraph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text style.
    pub fn variant(mut self, variant: TypographyVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Typography {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let base = base(metrics(self.variant, theme), color(self.variant, theme));
        let mut root = decorated(base, self.variant, theme);
        refine_style(&mut root, &self.style);
        root.children(self.children)
    }
}

/// Font size, line height and weight of a variant.
#[derive(Debug, PartialEq)]
struct TextMetrics {
    size: Pixels,
    line_height: Pixels,
    weight: FontWeight,
}

/// Returns the font size, line height and weight of a variant. The line heights are the
/// Tailwind v4 defaults of each size, or the `leading-*` class of the variant.
fn metrics(variant: TypographyVariant, theme: &Theme) -> TextMetrics {
    let text = |size: Pixels, line_height: f32, weight: FontWeight| TextMetrics {
        size,
        line_height: px(line_height),
        weight,
    };
    match variant {
        TypographyVariant::H1 => text(theme.text_4xl, 40., FontWeight::EXTRA_BOLD),
        TypographyVariant::H2 => text(theme.text_3xl, 36., FontWeight::SEMIBOLD),
        TypographyVariant::H3 => text(theme.text_2xl, 32., FontWeight::SEMIBOLD),
        TypographyVariant::H4 => text(theme.text_xl, 28., FontWeight::SEMIBOLD),
        TypographyVariant::P => text(theme.text_base, 28., FontWeight::NORMAL),
        TypographyVariant::Blockquote => text(theme.text_base, 24., FontWeight::NORMAL),
        TypographyVariant::Lead => text(theme.text_xl, 28., FontWeight::NORMAL),
        TypographyVariant::Large => text(theme.text_lg, 28., FontWeight::SEMIBOLD),
        TypographyVariant::Small => text(theme.text_sm, 14., FontWeight::MEDIUM),
        TypographyVariant::Muted => text(theme.text_sm, 20., FontWeight::NORMAL),
        TypographyVariant::InlineCode => text(theme.text_sm, 20., FontWeight::SEMIBOLD),
    }
}

/// The text color of a variant, or `None` to keep the inherited color.
fn color(variant: TypographyVariant, theme: &Theme) -> Option<Hsla> {
    match variant {
        TypographyVariant::Lead | TypographyVariant::Muted => Some(theme.muted_foreground),
        _ => None,
    }
}

/// The text of a variant: its size, line height, weight and color.
fn base(metrics: TextMetrics, color: Option<Hsla>) -> Div {
    div()
        .text_size(metrics.size)
        .line_height(metrics.line_height)
        .font_weight(metrics.weight)
        .when_some(color, |root, color| root.text_color(color))
}

/// Adds the border, padding, italic, background, radius and font family of a variant.
fn decorated(root: Div, variant: TypographyVariant, theme: &Theme) -> Div {
    match variant {
        TypographyVariant::H2 => root.border_b_1().border_color(theme.border).pb_2(),
        TypographyVariant::Blockquote => {
            root.border_l_2().border_color(theme.border).pl_6().italic()
        }
        TypographyVariant::InlineCode => root
            .rounded(px(4.))
            .bg(theme.muted)
            .px(px(4.8))
            .py(px(3.2))
            .font_family(theme.font_mono.clone()),
        _ => root,
    }
}

/// Applies the user style after the base styles. GPUI replaces the whole text style of an
/// element on refine, so a user `text_center` would drop the variant size and weight: the
/// user text properties are merged into the base ones instead.
fn refine_style(root: &mut Div, style: &StyleRefinement) {
    let mut text = root.style().text.clone().unwrap_or_default();
    if let Some(user_text) = &style.text {
        text.refine(user_text);
    }
    root.style().refine(style);
    root.style().text = Some(text);
}

#[cfg(test)]
mod tests {
    use gpui::{AbsoluteLength, DefiniteLength, Fill, FontStyle, rems};

    use super::*;

    const ALL: [TypographyVariant; 11] = [
        TypographyVariant::H1,
        TypographyVariant::H2,
        TypographyVariant::H3,
        TypographyVariant::H4,
        TypographyVariant::P,
        TypographyVariant::Blockquote,
        TypographyVariant::Lead,
        TypographyVariant::Large,
        TypographyVariant::Small,
        TypographyVariant::Muted,
        TypographyVariant::InlineCode,
    ];

    #[test]
    fn defaults() {
        for typography in [Typography::new(), Typography::default()] {
            assert_eq!(typography.variant, TypographyVariant::P);
            assert!(typography.children.is_empty());
        }
    }

    #[test]
    fn setters_store_values() {
        let typography = Typography::new()
            .variant(TypographyVariant::Muted)
            .child("Text");
        assert_eq!(typography.variant, TypographyVariant::Muted);
        assert_eq!(typography.children.len(), 1);
    }

    #[test]
    fn variant_metrics_follow_nova() {
        let theme = Theme::light();
        let expected = [
            (36., 40., FontWeight::EXTRA_BOLD),
            (30., 36., FontWeight::SEMIBOLD),
            (24., 32., FontWeight::SEMIBOLD),
            (20., 28., FontWeight::SEMIBOLD),
            (16., 28., FontWeight::NORMAL),
            (16., 24., FontWeight::NORMAL),
            (20., 28., FontWeight::NORMAL),
            (18., 28., FontWeight::SEMIBOLD),
            (14., 14., FontWeight::MEDIUM),
            (14., 20., FontWeight::NORMAL),
            (14., 20., FontWeight::SEMIBOLD),
        ];
        for (variant, (size, line_height, weight)) in ALL.into_iter().zip(expected) {
            assert_eq!(
                metrics(variant, &theme),
                TextMetrics {
                    size: px(size),
                    line_height: px(line_height),
                    weight
                },
                "{variant:?}"
            );
        }
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in ALL {
                let expected = match variant {
                    TypographyVariant::Lead | TypographyVariant::Muted => {
                        Some(theme.muted_foreground)
                    }
                    _ => None,
                };
                assert_eq!(
                    color(variant, &theme),
                    expected,
                    "{variant:?} {:?}",
                    theme.mode()
                );
            }
        }
    }

    #[test]
    fn decorations_follow_nova() {
        let absolute = |value: f32| Some(AbsoluteLength::Pixels(px(value)));
        let definite =
            |value: f32| Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(px(value))));
        for theme in [Theme::light(), Theme::dark()] {
            let mut blockquote = decorated(div(), TypographyVariant::Blockquote, &theme);
            let style = blockquote.style();
            assert_eq!(style.border_widths.left, absolute(2.));
            assert_eq!(style.border_color, Some(theme.border));
            assert_eq!(style.padding.left, Some(rems(1.5).into()));
            let font_style = style.text.as_ref().and_then(|text| text.font_style);
            assert_eq!(font_style, Some(FontStyle::Italic));

            let mut h2 = decorated(div(), TypographyVariant::H2, &theme);
            let style = h2.style();
            assert_eq!(style.border_widths.bottom, absolute(1.));
            assert_eq!(style.border_color, Some(theme.border));
            assert_eq!(style.padding.bottom, Some(rems(0.5).into()));

            let mut code = decorated(div(), TypographyVariant::InlineCode, &theme);
            let style = code.style();
            assert_eq!(style.background, Some(Fill::from(theme.muted)));
            assert_eq!(style.corner_radii.top_left, absolute(4.));
            assert_eq!(
                (style.padding.left, style.padding.top),
                (definite(4.8), definite(3.2))
            );
            let family = style
                .text
                .as_ref()
                .and_then(|text| text.font_family.clone());
            assert_eq!(family, Some(theme.font_mono.clone()));

            let mut p = decorated(div(), TypographyVariant::P, &theme);
            let style = p.style();
            assert_eq!(style.border_widths.left, None);
            assert_eq!(style.border_widths.bottom, None);
            assert_eq!(style.padding.left, None);
            assert_eq!(style.background, None);
        }
    }
}
