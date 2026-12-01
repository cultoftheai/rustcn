//! shadcn "zinc" design tokens stored as a GPUI global.

use gpui::{App, Global, Hsla, Pixels, hsla, px};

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

/// shadcn design tokens (zinc palette), installed as a GPUI global by [`crate::init`].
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
    pub radius_sm: Pixels,
    pub radius_md: Pixels,
    pub radius_lg: Pixels,
    pub radius_xl: Pixels,
    pub text_xs: Pixels,
    pub text_sm: Pixels,
    pub text_base: Pixels,
    pub text_lg: Pixels,
    pub text_xl: Pixels,
    pub text_2xl: Pixels,
}

impl Global for Theme {}

impl Theme {
    /// The light zinc theme.
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            background: hsl(0., 0., 100.),
            foreground: hsl(240., 10., 3.9),
            card: hsl(0., 0., 100.),
            card_foreground: hsl(240., 10., 3.9),
            popover: hsl(0., 0., 100.),
            popover_foreground: hsl(240., 10., 3.9),
            primary: hsl(240., 5.9, 10.),
            primary_foreground: hsl(0., 0., 98.),
            secondary: hsl(240., 4.8, 95.9),
            secondary_foreground: hsl(240., 5.9, 10.),
            muted: hsl(240., 4.8, 95.9),
            muted_foreground: hsl(240., 3.8, 46.1),
            accent: hsl(240., 4.8, 95.9),
            accent_foreground: hsl(240., 5.9, 10.),
            destructive: hsl(0., 84.2, 60.2),
            destructive_foreground: hsl(0., 0., 98.),
            border: hsl(240., 5.9, 90.),
            input: hsl(240., 5.9, 90.),
            ring: hsl(240., 10., 3.9),
            radius_sm: px(4.),
            radius_md: px(6.),
            radius_lg: px(8.),
            radius_xl: px(12.),
            text_xs: px(12.),
            text_sm: px(14.),
            text_base: px(16.),
            text_lg: px(18.),
            text_xl: px(20.),
            text_2xl: px(24.),
        }
    }

    /// The dark zinc theme.
    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            background: hsl(240., 10., 3.9),
            foreground: hsl(0., 0., 98.),
            card: hsl(240., 10., 3.9),
            card_foreground: hsl(0., 0., 98.),
            popover: hsl(240., 10., 3.9),
            popover_foreground: hsl(0., 0., 98.),
            primary: hsl(0., 0., 98.),
            primary_foreground: hsl(240., 5.9, 10.),
            secondary: hsl(240., 3.7, 15.9),
            secondary_foreground: hsl(0., 0., 98.),
            muted: hsl(240., 3.7, 15.9),
            muted_foreground: hsl(240., 5., 64.9),
            accent: hsl(240., 3.7, 15.9),
            accent_foreground: hsl(0., 0., 98.),
            destructive: hsl(358.7, 100., 69.6),
            destructive_foreground: hsl(0., 0., 98.),
            border: hsl(240., 3.7, 15.9),
            input: hsl(240., 3.7, 15.9),
            ring: hsl(240., 4.9, 83.9),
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
    }

    #[test]
    fn light_tokens_match_shadcn_zinc() {
        let theme = Theme::light();
        assert_eq!(theme.background, hsla(0., 0., 1., 1.));
        assert_eq!(theme.destructive, hsl(0., 84.2, 60.2));
        assert_eq!(theme.radius_xl, px(12.));
    }

    #[test]
    fn dark_destructive_matches_shadcn() {
        assert_eq!(Theme::dark().destructive, hsl(358.7, 100., 69.6));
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
