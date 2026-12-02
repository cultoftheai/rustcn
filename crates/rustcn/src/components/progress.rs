//! shadcn `<Progress>`.

use gpui::{
    AnyElement, App, Div, FontWeight, SharedString, StyleRefinement, Window, div, prelude::*, px,
    relative,
};

use crate::theme::{ActiveTheme, Theme};

/// A bar that shows the completion of a task, with an optional label and value text above it.
#[derive(IntoElement, Default)]
pub struct Progress {
    value: f32,
    label: Option<AnyElement>,
    show_value: bool,
    style: StyleRefinement,
}

impl_styled!(Progress);

impl Progress {
    /// Creates an empty progress bar without a label or value text.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the completion, a percentage from `0.` to `100.`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// Sets the label slot, shown above the track on the left.
    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = Some(label.into_any_element());
        self
    }

    /// Shows the value as a whole percent above the track on the right.
    pub fn show_value(mut self, show_value: bool) -> Self {
        self.show_value = show_value;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let header = header(
            self.label,
            self.show_value.then(|| value_text(self.value)),
            theme,
        );
        let mut root = root();
        root.style().refine(&self.style);
        root.children(header)
            .child(track(theme).child(indicator(theme, fraction(self.value))))
    }
}

/// The root: a column that fills the width of its parent, 12px between the header and the track.
fn root() -> Div {
    div().w_full().flex().flex_col().gap_3()
}

/// The row with the label on the left and the value text on the right, when one of them is set.
fn header(label: Option<AnyElement>, value: Option<SharedString>, theme: &Theme) -> Option<Div> {
    if label.is_none() && value.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .items_center()
            .gap_3()
            .children(label.map(|label| label_text(label, theme)))
            .children(value.map(|value| value_element(value, theme))),
    )
}

/// The label in 14px medium text.
fn label_text(label: AnyElement, theme: &Theme) -> Div {
    div()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .child(label)
}

/// The value text in 14px muted text, pushed to the right end of the header.
fn value_element(value: SharedString, theme: &Theme) -> Div {
    div()
        .ml_auto()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .text_color(theme.muted_foreground)
        .child(value)
}

/// The 4px high muted bar with round ends.
fn track(theme: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .w_full()
        .items_center()
        .overflow_x_hidden()
        .h(px(4.))
        .bg(theme.muted)
        .rounded_full()
}

/// The filled part of the track. GPUI clips to a rectangle, so the indicator rounds its own
/// left end, and its right end when it fills the track.
fn indicator(theme: &Theme, fraction: f32) -> Div {
    div()
        .h_full()
        .w(relative(fraction))
        .bg(theme.primary)
        .rounded_l_full()
        .when(fraction >= 1., |indicator| indicator.rounded_r_full())
}

/// The filled part of the track, from `0.` to `1.`.
fn fraction(value: f32) -> f32 {
    (value / 100.).clamp(0., 1.)
}

/// The value as a whole percent, like the default format of Base UI.
fn value_text(value: f32) -> SharedString {
    format!("{}%", (fraction(value) * 100.).round()).into()
}

#[cfg(test)]
mod tests {
    use gpui::AbsoluteLength;

    use super::*;

    fn full() -> Option<AbsoluteLength> {
        Some(AbsoluteLength::Pixels(px(9999.)))
    }

    #[test]
    fn defaults() {
        for progress in [Progress::new(), Progress::default()] {
            assert_eq!(progress.value, 0.);
            assert!(progress.label.is_none());
            assert!(!progress.show_value);
        }
    }

    #[test]
    fn setters_store_values() {
        let progress = Progress::new()
            .value(56.)
            .label("Upload progress")
            .show_value(true);
        assert_eq!(progress.value, 56.);
        assert!(progress.label.is_some());
        assert!(progress.show_value);
    }

    #[test]
    fn parts_use_theme_tokens() {
        for theme in [Theme::light(), Theme::dark()] {
            let mut track = track(&theme);
            assert_eq!(track.style().background, Some(theme.muted.into()));
            assert_eq!(track.style().size.height, Some(px(4.).into()));
            assert_eq!(track.style().corner_radii.top_left, full());
            assert_eq!(track.style().corner_radii.bottom_right, full());
            let mut indicator = indicator(&theme, 0.5);
            assert_eq!(indicator.style().background, Some(theme.primary.into()));
        }
    }

    #[test]
    fn fraction_clamps_value() {
        assert_eq!(fraction(13.), 0.13);
        assert_eq!(fraction(0.), 0.);
        assert_eq!(fraction(100.), 1.);
        assert_eq!(fraction(-5.), 0.);
        assert_eq!(fraction(150.), 1.);
    }

    #[test]
    fn indicator_width_follows_fraction() {
        let mut indicator = indicator(&Theme::light(), 0.66);
        assert_eq!(indicator.style().size.width, Some(relative(0.66).into()));
    }

    #[test]
    fn indicator_rounds_its_right_end_only_when_full() {
        let theme = Theme::light();
        let mut half = indicator(&theme, 0.5);
        let radii = half.style().corner_radii.clone();
        assert_eq!(radii.top_left, full());
        assert_eq!(radii.bottom_left, full());
        assert_eq!(radii.top_right, None);
        let mut whole = indicator(&theme, 1.);
        let radii = whole.style().corner_radii.clone();
        assert_eq!(radii.top_right, full());
        assert_eq!(radii.bottom_right, full());
    }

    #[test]
    fn value_text_is_a_rounded_percent() {
        assert_eq!(value_text(56.), "56%");
        assert_eq!(value_text(12.6), "13%");
        assert_eq!(value_text(0.), "0%");
        assert_eq!(value_text(150.), "100%");
    }

    #[test]
    fn root_fills_the_width() {
        assert_eq!(root().style().size.width, Some(relative(1.).into()));
    }
}
