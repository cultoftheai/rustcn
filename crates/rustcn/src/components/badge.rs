//! shadcn `<Badge>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, Pixels, Refineable, Stateful,
    StyleRefinement, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    components::spinner::Spinner,
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

/// Visual style of a [`Badge`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A small pill label. Its id defaults to the call site of [`Badge::new`];
/// set [`Badge::id`] when creating clickable badges in a loop.
#[derive(IntoElement)]
pub struct Badge {
    id: ElementId,
    variant: BadgeVariant,
    icon_start: Option<IconName>,
    icon_end: Option<IconName>,
    spinner_start: Option<Spinner>,
    spinner_end: Option<Spinner>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Badge);
impl_parent_element!(Badge);

impl Default for Badge {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Badge {
    /// Creates a default badge identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: BadgeVariant::default(),
            icon_start: None,
            icon_end: None,
            spinner_start: None,
            spinner_end: None,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Shows an icon before the label, with less padding on that side.
    pub fn icon_start(mut self, icon: IconName) -> Self {
        self.icon_start = Some(icon);
        self
    }

    /// Shows an icon after the label, with less padding on that side.
    pub fn icon_end(mut self, icon: IconName) -> Self {
        self.icon_end = Some(icon);
        self
    }

    /// Shows a 12px spinner before the label, with less padding on that side.
    pub fn spinner_start(mut self, spinner: Spinner) -> Self {
        self.spinner_start = Some(spinner);
        self
    }

    /// Shows a 12px spinner after the label, with less padding on that side.
    pub fn spinner_end(mut self, spinner: Spinner) -> Self {
        self.spinner_end = Some(spinner);
        self
    }

    /// Makes the badge act as a link: it calls `handler` on click and reacts to hover.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = colors(self.variant, theme);
        let hover = hover(self.variant, self.on_click.is_some(), theme);
        let (left, right) = padding(
            self.icon_start.is_some() || self.spinner_start.is_some(),
            self.icon_end.is_some() || self.spinner_end.is_some(),
        );
        let base = base(self.id, &colors, theme).pl(left).pr(right);
        let mut root = interactive(base, hover, self.on_click);
        refine_style(&mut root, &self.style);
        root.children(self.icon_start.map(sized_icon))
            .children(self.spinner_start.map(sized_spinner))
            .children(self.children)
            .children(self.spinner_end.map(sized_spinner))
            .children(self.icon_end.map(sized_icon))
    }
}

/// Colors of a badge variant at rest.
#[derive(Debug, PartialEq)]
struct BadgeColors {
    background: Hsla,
    foreground: Hsla,
    border: Hsla,
}

/// Returns the background, text and border colors of a variant.
fn colors(variant: BadgeVariant, theme: &Theme) -> BadgeColors {
    let filled = |background: Hsla, foreground: Hsla| BadgeColors {
        background,
        foreground,
        border: transparent_black(),
    };
    match variant {
        BadgeVariant::Default => filled(theme.primary, theme.primary_foreground),
        BadgeVariant::Secondary => filled(theme.secondary, theme.secondary_foreground),
        BadgeVariant::Destructive => {
            let tint = if theme.mode() == ThemeMode::Dark {
                0.2
            } else {
                0.1
            };
            filled(theme.destructive.opacity(tint), theme.destructive)
        }
        BadgeVariant::Outline => BadgeColors {
            border: theme.border,
            ..filled(transparent_black(), theme.foreground)
        },
        BadgeVariant::Ghost => filled(transparent_black(), theme.foreground),
        BadgeVariant::Link => filled(transparent_black(), theme.primary),
    }
}

/// Colors of a badge variant under the mouse.
#[derive(Debug, PartialEq)]
struct BadgeHover {
    background: Hsla,
    foreground: Hsla,
    underline: bool,
}

/// The hover style of a variant. `Ghost` and `Link` always have one; the other variants
/// only when the badge is clickable, like the `[a]:hover:` rules of shadcn.
fn hover(variant: BadgeVariant, clickable: bool, theme: &Theme) -> Option<BadgeHover> {
    let tinted = |background: Hsla, foreground: Hsla| BadgeHover {
        background,
        foreground,
        underline: false,
    };
    match variant {
        BadgeVariant::Ghost => {
            let background = if theme.mode() == ThemeMode::Dark {
                theme.muted.opacity(0.5)
            } else {
                theme.muted
            };
            Some(tinted(background, theme.muted_foreground))
        }
        BadgeVariant::Link => Some(BadgeHover {
            underline: true,
            ..tinted(transparent_black(), theme.primary)
        }),
        _ if !clickable => None,
        BadgeVariant::Default => Some(tinted(theme.primary.opacity(0.8), theme.primary_foreground)),
        BadgeVariant::Secondary => Some(tinted(
            theme.secondary.opacity(0.8),
            theme.secondary_foreground,
        )),
        BadgeVariant::Destructive => {
            Some(tinted(theme.destructive.opacity(0.2), theme.destructive))
        }
        BadgeVariant::Outline => Some(tinted(theme.muted, theme.muted_foreground)),
    }
}

/// The left and right padding: 6px on the side of an icon, 8px otherwise.
fn padding(icon_start: bool, icon_end: bool) -> (Pixels, Pixels) {
    let side = |icon: bool| if icon { px(6.) } else { px(8.) };
    (side(icon_start), side(icon_end))
}

/// The pill: a 20px high row with 12px medium text in the colors of its variant.
fn base(id: ElementId, colors: &BadgeColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .h(px(20.))
        .gap_1()
        .py_0p5()
        .rounded_full()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_color(colors.foreground)
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
}

fn sized_icon(icon: IconName) -> Icon {
    Icon::new(icon).size(px(12.))
}

/// The spinner at 12px, whatever size its user set, like the `!` of `[&>svg]:size-3!`.
fn sized_spinner(spinner: Spinner) -> Spinner {
    spinner.size(px(12.))
}

/// Adds the hover style, and the pointing hand and click handler of a clickable badge.
fn interactive(
    badge: Stateful<Div>,
    hover: Option<BadgeHover>,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    badge
        .when_some(hover, |badge, hover| {
            badge.hover(move |style| {
                let style = style.bg(hover.background).text_color(hover.foreground);
                if hover.underline {
                    style.underline()
                } else {
                    style
                }
            })
        })
        .when_some(on_click, |badge, handler| {
            badge.cursor_pointer().on_click(handler)
        })
}

/// Applies the user style after the base styles. GPUI replaces the whole text style of an
/// element on refine, so a user `text_color` would drop the badge text size and weight: the
/// user text properties are merged into the base ones instead.
fn refine_style(root: &mut Stateful<Div>, style: &StyleRefinement) {
    let mut text = root.style().text.clone().unwrap_or_default();
    if let Some(user_text) = &style.text {
        text.refine(user_text);
    }
    root.style().refine(style);
    root.style().text = Some(text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let badge = Badge::default().child("Badge");
        assert_eq!(badge.variant, BadgeVariant::Default);
        assert_eq!(badge.icon_start, None);
        assert_eq!(badge.icon_end, None);
        assert!(badge.spinner_start.is_none());
        assert!(badge.spinner_end.is_none());
        assert!(badge.on_click.is_none());
        assert_eq!(badge.children.len(), 1);
    }

    #[test]
    fn setters_store_values() {
        let badge = Badge::new()
            .id("verified")
            .variant(BadgeVariant::Secondary)
            .icon_start(IconName::BadgeCheck)
            .icon_end(IconName::Bookmark)
            .spinner_start(Spinner::new())
            .spinner_end(Spinner::new())
            .on_click(|_, _, _| {})
            .child("Verified");
        assert_eq!(badge.id, ElementId::Name("verified".into()));
        assert_eq!(badge.variant, BadgeVariant::Secondary);
        assert_eq!(badge.icon_start, Some(IconName::BadgeCheck));
        assert_eq!(badge.icon_end, Some(IconName::Bookmark));
        assert!(badge.spinner_start.is_some());
        assert!(badge.spinner_end.is_some());
        assert!(badge.on_click.is_some());
        assert_eq!(badge.children.len(), 1);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Badge::new();
        let second = Badge::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = transparent_black();
        let cases = [
            (
                &light,
                BadgeVariant::Default,
                light.primary,
                light.primary_foreground,
                none,
            ),
            (
                &light,
                BadgeVariant::Secondary,
                light.secondary,
                light.secondary_foreground,
                none,
            ),
            (
                &light,
                BadgeVariant::Destructive,
                light.destructive.opacity(0.1),
                light.destructive,
                none,
            ),
            (
                &dark,
                BadgeVariant::Destructive,
                dark.destructive.opacity(0.2),
                dark.destructive,
                none,
            ),
            (
                &light,
                BadgeVariant::Outline,
                none,
                light.foreground,
                light.border,
            ),
            (&light, BadgeVariant::Ghost, none, light.foreground, none),
            (&light, BadgeVariant::Link, none, light.primary, none),
        ];
        for (theme, variant, background, foreground, border) in cases {
            assert_eq!(
                colors(variant, theme),
                BadgeColors {
                    background,
                    foreground,
                    border
                },
                "{variant:?} {:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn hover_colors_follow_nova() {
        let light = Theme::light();
        let dark = Theme::dark();
        let tinted = |background: Hsla, foreground: Hsla| {
            Some(BadgeHover {
                background,
                foreground,
                underline: false,
            })
        };
        let link = || {
            Some(BadgeHover {
                background: transparent_black(),
                foreground: light.primary,
                underline: true,
            })
        };
        let cases = [
            (&light, BadgeVariant::Default, false, None),
            (&light, BadgeVariant::Secondary, false, None),
            (&light, BadgeVariant::Destructive, false, None),
            (&light, BadgeVariant::Outline, false, None),
            (
                &light,
                BadgeVariant::Default,
                true,
                tinted(light.primary.opacity(0.8), light.primary_foreground),
            ),
            (
                &light,
                BadgeVariant::Secondary,
                true,
                tinted(light.secondary.opacity(0.8), light.secondary_foreground),
            ),
            (
                &light,
                BadgeVariant::Destructive,
                true,
                tinted(light.destructive.opacity(0.2), light.destructive),
            ),
            (
                &dark,
                BadgeVariant::Destructive,
                true,
                tinted(dark.destructive.opacity(0.2), dark.destructive),
            ),
            (
                &light,
                BadgeVariant::Outline,
                true,
                tinted(light.muted, light.muted_foreground),
            ),
            (
                &light,
                BadgeVariant::Ghost,
                false,
                tinted(light.muted, light.muted_foreground),
            ),
            (
                &light,
                BadgeVariant::Ghost,
                true,
                tinted(light.muted, light.muted_foreground),
            ),
            (
                &dark,
                BadgeVariant::Ghost,
                false,
                tinted(dark.muted.opacity(0.5), dark.muted_foreground),
            ),
            (&light, BadgeVariant::Link, false, link()),
            (&light, BadgeVariant::Link, true, link()),
        ];
        for (theme, variant, clickable, expected) in cases {
            assert_eq!(
                hover(variant, clickable, theme),
                expected,
                "{variant:?} clickable {clickable} {:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn icon_side_has_less_padding() {
        assert_eq!(padding(false, false), (px(8.), px(8.)));
        assert_eq!(padding(true, false), (px(6.), px(8.)));
        assert_eq!(padding(false, true), (px(8.), px(6.)));
        assert_eq!(padding(true, true), (px(6.), px(6.)));
    }
}
