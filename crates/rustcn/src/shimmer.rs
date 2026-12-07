//! The shadcn `shimmer` utility: a highlight that sweeps across a text in a loop.

use std::{panic::Location, rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, App, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    StyledText, TextRun, TextStyle, Window, px,
};

use crate::{
    oklch::{lightness, mix, tint},
    theme::{ActiveTheme, ThemeMode},
};

/// One sweep, like `--shimmer-duration`: 2s.
const PERIOD: Duration = Duration::from_secs(2);

/// A line of text in the inherited text style, with a highlight that sweeps across it from
/// start to end every 2 seconds, like the shadcn `shimmer` utility class. The highlight comes
/// from the text color: a faded color in light mode, a brighter one in dark mode.
///
/// CSS paints the text with a gradient (`background-clip: text`). GPUI paints a glyph in one
/// color, so each glyph takes the gradient color at its center.
///
/// Its id defaults to the call site of [`Shimmer::new`]; set [`Shimmer::id`] when creating
/// shimmers in a loop.
#[derive(IntoElement)]
pub struct Shimmer {
    id: ElementId,
    text: SharedString,
}

impl Shimmer {
    /// Creates a shimmering line of text, identified by its call site.
    #[track_caller]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            text: text.into(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for Shimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = window.text_style();
        let sweep = Rc::new(Sweep::new(&self.text, style, cx.theme().mode(), window));
        StyledText::new(self.text).with_animation(
            self.id,
            Animation::new(PERIOD).repeat(),
            move |text, delta| text.with_runs(sweep.runs(delta)),
        )
    }
}

/// A glyph of the text: its length in bytes and the x of its center.
struct Glyph {
    len: usize,
    center: Pixels,
}

/// The glyphs of a text and the colors of the highlight that sweeps across them.
struct Sweep {
    style: TextStyle,
    glyphs: Vec<Glyph>,
    width: Pixels,
    spread: Pixels,
    highlight: Hsla,
}

impl Sweep {
    /// Shapes `text` in `style` to place its glyphs. The spread of the highlight is
    /// `3ch + 40px`, like `--shimmer-spread`.
    fn new(text: &SharedString, style: TextStyle, mode: ThemeMode, window: &Window) -> Self {
        let font_size = style.font_size.to_pixels(window.rem_size());
        let run = |len: usize| [style.to_run(len)];
        let shape = |text: SharedString| {
            let len = text.len();
            window
                .text_system()
                .shape_line(text, font_size, &run(len), None)
        };
        let line = shape(text.replace('\n', " ").into());
        let glyphs = text
            .char_indices()
            .map(|(start, char)| {
                let end = start + char.len_utf8();
                Glyph {
                    len: end - start,
                    center: (line.x_for_index(start) + line.x_for_index(end)) / 2.,
                }
            })
            .collect();
        let spread = shape("0".into()).width * 3. + px(40.);
        Self {
            highlight: highlight(style.color, mode),
            width: line.width,
            glyphs,
            spread,
            style,
        }
    }

    /// One run per glyph, in its color at `delta` (0 to 1) of the sweep.
    fn runs(&self, delta: f32) -> Vec<TextRun> {
        let center = highlight_center(delta, self.width, self.spread);
        self.glyphs
            .iter()
            .map(|glyph| TextRun {
                color: glyph_color(
                    glyph.center,
                    center,
                    self.spread,
                    self.style.color,
                    self.highlight,
                ),
                ..self.style.to_run(glyph.len)
            })
            .collect()
    }
}

/// The highlight color of a text color: `currentColor` at 20% of its alpha in light mode;
/// in dark mode its OKLCH lightness raised by 0.4 (at least 0.8) and its alpha by 0.4.
fn highlight(base: Hsla, mode: ThemeMode) -> Hsla {
    match mode {
        ThemeMode::Light => base.opacity(0.2),
        ThemeMode::Dark => Hsla {
            a: (base.a + 0.4).min(1.),
            ..tint(base, (lightness(base) + 0.4).clamp(0.8, 1.), 1.)
        },
    }
}

/// The x of the highlight center at `delta` (0 to 1) of the sweep: from one spread before the
/// text to one spread after it, like the `tw-shimmer` keyframes.
fn highlight_center(delta: f32, width: Pixels, spread: Pixels) -> Pixels {
    -spread + (width + spread * 2.) * delta
}

/// The gradient color at `x`: the highlight at its center, fading in OKLCH to the base color
/// one spread away.
fn glyph_color(x: Pixels, center: Pixels, spread: Pixels, base: Hsla, highlight: Hsla) -> Hsla {
    let distance = ((x - center).abs() / spread).min(1.);
    mix(highlight, base, distance)
}

#[cfg(test)]
mod tests {
    use gpui::hsla;

    use super::*;

    #[test]
    fn id_defaults_to_call_site() {
        let shimmer = Shimmer::new("Thinking...");
        assert!(matches!(shimmer.id, ElementId::CodeLocation(_)));
        assert_eq!(shimmer.text, SharedString::from("Thinking..."));
        let shimmer = shimmer.id("status");
        assert_eq!(shimmer.id, ElementId::from("status"));
    }

    #[test]
    fn highlight_sweeps_from_before_to_after_the_text() {
        let (width, spread) = (px(100.), px(60.));
        assert_eq!(highlight_center(0., width, spread), px(-60.));
        assert_eq!(highlight_center(0.5, width, spread), px(50.));
        assert_eq!(highlight_center(1., width, spread), px(160.));
    }

    #[test]
    fn light_highlight_fades_the_text_color() {
        let base = hsla(0., 0., 0.45, 1.);
        assert_eq!(highlight(base, ThemeMode::Light), hsla(0., 0., 0.45, 0.2));
    }

    #[test]
    fn dark_highlight_brightens_the_text_color() {
        let highlight = highlight(hsla(0., 0., 0.64, 0.5), ThemeMode::Dark);
        assert!((lightness(highlight) - 1.).abs() < 0.01, "{highlight:?}");
        assert!((highlight.a - 0.9).abs() < 1e-6, "{highlight:?}");
    }

    #[test]
    fn glyph_color_fades_from_the_highlight_to_the_base() {
        let base = hsla(0., 0., 0.45, 1.);
        let highlight = highlight(base, ThemeMode::Light);
        let spread = px(60.);
        let at = |x: f32| glyph_color(px(x), px(100.), spread, base, highlight);
        assert_eq!(at(100.).a, highlight.a);
        assert!((at(130.).a - 0.6).abs() < 1e-3);
        assert!((at(70.).a - 0.6).abs() < 1e-3);
        assert_eq!(at(160.).a, 1.);
        assert_eq!(at(300.).a, 1.);
    }
}
