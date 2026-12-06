//! shadcn v4 design tokens stored as a GPUI global.

use gpui::{App, Global, Hsla, Pixels, SharedString, hsla, px};

use crate::fonts::{FONT_MONO, FONT_SANS};

/// Light or dark color scheme.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    /// Returns the opposite mode.
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// shadcn v4 design tokens, from `:root` and `.dark` in `apps/v4/app/globals.css`, installed
/// as a GPUI global by [`crate::init`]. Radii follow `--radius: 0.625rem`.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    mode: ThemeMode,
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub popover: Hsla,
    pub popover_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub destructive: Hsla,
    pub destructive_foreground: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    /// The background of selected text (`::selection` in `globals.css`).
    pub selection: Hsla,
    /// The color of selected text.
    pub selection_foreground: Hsla,
    /// The first chart color (`--chart-1`), the same in both themes.
    pub chart_1: Hsla,
    /// The second chart color (`--chart-2`), the same in both themes.
    pub chart_2: Hsla,
    /// The third chart color (`--chart-3`), the same in both themes.
    pub chart_3: Hsla,
    /// The fourth chart color (`--chart-4`), the same in both themes.
    pub chart_4: Hsla,
    /// The fifth chart color (`--chart-5`), the same in both themes.
    pub chart_5: Hsla,
    /// The background of a sidebar (`--sidebar`).
    pub sidebar: Hsla,
    /// The text of a sidebar (`--sidebar-foreground`).
    pub sidebar_foreground: Hsla,
    /// The background of a highlighted element in a sidebar (`--sidebar-primary`).
    pub sidebar_primary: Hsla,
    /// The text on [`Theme::sidebar_primary`] (`--sidebar-primary-foreground`).
    pub sidebar_primary_foreground: Hsla,
    /// The background of a hovered or active sidebar item (`--sidebar-accent`).
    pub sidebar_accent: Hsla,
    /// The text on [`Theme::sidebar_accent`] (`--sidebar-accent-foreground`).
    pub sidebar_accent_foreground: Hsla,
    /// The borders and separators of a sidebar (`--sidebar-border`).
    pub sidebar_border: Hsla,
    pub radius_sm: Pixels,
    pub radius_md: Pixels,
    pub radius_lg: Pixels,
    pub radius_xl: Pixels,
    pub radius_2xl: Pixels,
    pub text_xs: Pixels,
    pub text_sm: Pixels,
    pub text_base: Pixels,
    pub text_lg: Pixels,
    pub text_xl: Pixels,
    pub text_2xl: Pixels,
    pub text_3xl: Pixels,
    pub text_4xl: Pixels,
    /// The text font family. [`crate::init`] registers it; set it on the root of a window
    /// with `font_family(theme.font_sans.clone())`.
    pub font_sans: SharedString,
    /// The code font family.
    pub font_mono: SharedString,
}

impl Global for Theme {}

impl Theme {
    /// The light theme (`:root`).
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            background: hsl(0., 0., 100.),
            foreground: hsl(0., 0., 0.),
            card: hsl(0., 0., 100.),
            card_foreground: hsl(0., 0., 0.),
            popover: hsl(0., 0., 100.),
            popover_foreground: hsl(0., 0., 0.),
            primary: hsl(0., 0., 9.1),
            primary_foreground: hsl(0., 0., 98.),
            secondary: hsl(0., 0., 96.1),
            secondary_foreground: hsl(0., 0., 9.1),
            muted: hsl(0., 0., 96.1),
            muted_foreground: hsl(0., 0., 45.2),
            accent: hsl(0., 0., 96.1),
            accent_foreground: hsl(0., 0., 9.1),
            destructive: hsl(357.2, 100., 45.3),
            destructive_foreground: hsl(359.7, 59.4, 96.9),
            border: hsl(0., 0., 89.8),
            input: hsl(0., 0., 89.8),
            ring: hsl(0., 0., 63.),
            selection: hsl(0., 0., 0.),
            selection_foreground: hsl(0., 0., 100.),
            chart_1: hsl(210.7, 100., 77.8),
            chart_2: hsl(216.3, 100., 58.5),
            chart_3: hsl(221.3, 97.1, 53.5),
            chart_4: hsl(225.3, 84.1, 49.),
            chart_5: hsl(227.1, 75.7, 41.1),
            sidebar: hsl(0., 0., 98.),
            sidebar_foreground: hsl(0., 0., 0.),
            sidebar_primary: hsl(0., 0., 9.1),
            sidebar_primary_foreground: hsl(0., 0., 98.),
            sidebar_accent: hsl(0., 0., 96.1),
            sidebar_accent_foreground: hsl(0., 0., 9.1),
            sidebar_border: hsl(0., 0., 89.8),
            radius_sm: px(6.),
            radius_md: px(8.),
            radius_lg: px(10.),
            radius_xl: px(14.),
            radius_2xl: px(18.),
            text_xs: px(12.),
            text_sm: px(14.),
            text_base: px(16.),
            text_lg: px(18.),
            text_xl: px(20.),
            text_2xl: px(24.),
            text_3xl: px(30.),
            text_4xl: px(36.),
            font_sans: FONT_SANS.into(),
            font_mono: FONT_MONO.into(),
        }
    }

    /// The dark theme (`.dark`).
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            background: hsl(0., 0., 3.9),
            foreground: hsl(0., 0., 98.),
            card: hsl(0., 0., 9.1),
            card_foreground: hsl(0., 0., 98.),
            popover: hsl(0., 0., 9.1),
            popover_foreground: hsl(0., 0., 98.),
            primary: hsl(0., 0., 89.8),
            primary_foreground: hsl(0., 0., 9.1),
            secondary: hsl(0., 0., 14.9),
            secondary_foreground: hsl(0., 0., 98.),
            muted: hsl(0., 0., 14.9),
            muted_foreground: hsl(0., 0., 63.),
            accent: hsl(0., 0., 25.),
            accent_foreground: hsl(0., 0., 98.),
            destructive: hsl(358.7, 100., 69.6),
            destructive_foreground: hsl(358.9, 74.7, 50.3),
            border: hsl(0., 0., 100.).opacity(0.1),
            input: hsl(0., 0., 100.).opacity(0.15),
            ring: hsl(0., 0., 45.2),
            selection: hsl(0., 0., 89.8),
            selection_foreground: hsl(0., 0., 9.1),
            sidebar: hsl(0., 0., 9.1),
            sidebar_foreground: hsl(0., 0., 98.),
            sidebar_primary: hsl(225.3, 84.1, 49.),
            sidebar_primary_foreground: hsl(0., 0., 98.),
            sidebar_accent: hsl(0., 0., 14.9),
            sidebar_accent_foreground: hsl(0., 0., 98.),
            sidebar_border: hsl(0., 0., 100.).opacity(0.1),
            ..Self::light()
        }
    }

    /// The theme for the given mode.
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    /// The color scheme of this theme.
    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// Replaces the global theme with the one for `mode` and redraws all windows.
    pub fn set_mode(mode: ThemeMode, cx: &mut App) {
        cx.set_global(Self::for_mode(mode));
        cx.refresh_windows();
    }

    /// Switches the global theme between light and dark.
    pub fn toggle(cx: &mut App) {
        Self::set_mode(cx.theme().mode.toggled(), cx);
    }
}

/// Access to the global [`Theme`]; requires [`crate::init`] to have run.
pub trait ActiveTheme {
    /// The current theme.
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// Builds an opaque color from CSS-style HSL values (degrees and percentages).
fn hsl(hue: f32, saturation: f32, lightness: f32) -> Hsla {
    hsla(hue / 360., saturation / 100., lightness / 100., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[test]
    fn light_and_dark_tokens_differ() {
        let (light, dark) = (Theme::light(), Theme::dark());
        assert_eq!(light.mode(), ThemeMode::Light);
        assert_eq!(dark.mode(), ThemeMode::Dark);
        assert_ne!(light.background, dark.background);
        assert_ne!(light.primary, dark.primary);
        assert_eq!(light.radius_md, dark.radius_md);
        assert_eq!(light.text_4xl, dark.text_4xl);
        assert_eq!(light.radius_2xl, dark.radius_2xl);
    }

    #[test]
    fn light_tokens_match_shadcn_v4() {
        let theme = Theme::light();
        assert_eq!(theme.background, hsla(0., 0., 1., 1.));
        assert_eq!(theme.primary, hsl(0., 0., 9.1));
        assert_eq!(theme.destructive, hsl(357.2, 100., 45.3));
        assert_eq!(theme.muted_foreground, hsl(0., 0., 45.2));
        assert_eq!(theme.selection, hsl(0., 0., 0.));
        assert_eq!(theme.selection_foreground, hsl(0., 0., 100.));
        assert_eq!(
            (
                theme.radius_sm,
                theme.radius_md,
                theme.radius_lg,
                theme.radius_xl,
                theme.radius_2xl
            ),
            (px(6.), px(8.), px(10.), px(14.), px(18.))
        );
        assert_eq!(
            (theme.text_2xl, theme.text_3xl, theme.text_4xl),
            (px(24.), px(30.), px(36.))
        );
    }

    #[test]
    fn dark_tokens_match_shadcn_v4() {
        let theme = Theme::dark();
        assert_eq!(theme.background, hsl(0., 0., 3.9));
        assert_eq!(theme.destructive, hsl(358.7, 100., 69.6));
        assert_eq!(theme.border, hsla(0., 0., 1., 0.1));
        assert_eq!(theme.input, hsla(0., 0., 1., 0.15));
        assert_eq!(theme.selection, hsl(0., 0., 89.8));
        assert_eq!(theme.selection_foreground, hsl(0., 0., 9.1));
    }

    #[test]
    fn chart_tokens_match_shadcn_v4() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(
                (
                    theme.chart_1,
                    theme.chart_2,
                    theme.chart_3,
                    theme.chart_4,
                    theme.chart_5
                ),
                (
                    hsl(210.7, 100., 77.8),
                    hsl(216.3, 100., 58.5),
                    hsl(221.3, 97.1, 53.5),
                    hsl(225.3, 84.1, 49.),
                    hsl(227.1, 75.7, 41.1)
                ),
                "{:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn sidebar_tokens_match_shadcn_v4() {
        let sidebar_tokens = |theme: Theme| {
            [
                theme.sidebar,
                theme.sidebar_foreground,
                theme.sidebar_primary,
                theme.sidebar_primary_foreground,
                theme.sidebar_accent,
                theme.sidebar_accent_foreground,
                theme.sidebar_border,
            ]
        };
        assert_eq!(
            sidebar_tokens(Theme::light()),
            [
                hsl(0., 0., 98.),
                hsl(0., 0., 0.),
                hsl(0., 0., 9.1),
                hsl(0., 0., 98.),
                hsl(0., 0., 96.1),
                hsl(0., 0., 9.1),
                hsl(0., 0., 89.8),
            ]
        );
        assert_eq!(
            sidebar_tokens(Theme::dark()),
            [
                hsl(0., 0., 9.1),
                hsl(0., 0., 98.),
                hsl(225.3, 84.1, 49.),
                hsl(0., 0., 98.),
                hsl(0., 0., 14.9),
                hsl(0., 0., 98.),
                hsla(0., 0., 1., 0.1),
            ]
        );
    }

    #[test]
    fn mode_toggles() {
        assert_eq!(ThemeMode::Light.toggled(), ThemeMode::Dark);
        assert_eq!(ThemeMode::Dark.toggled(), ThemeMode::Light);
    }

    #[gpui::test]
    fn toggle_swaps_global_theme(cx: &mut TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            Theme::toggle(cx);
            assert_eq!(cx.theme(), &Theme::dark());
            Theme::toggle(cx);
            assert_eq!(cx.theme().mode(), ThemeMode::Light);
        });
    }
}
