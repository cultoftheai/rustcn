//! shadcn `<Progress>`.

use gpui::{App, StyleRefinement, Window, div, prelude::*, px, relative};

use crate::theme::ActiveTheme;

/// A horizontal bar showing completion from 0 to 100 percent.
#[derive(IntoElement, Default)]
pub struct Progress {
    value: f32,
    style: StyleRefinement,
}

impl_styled!(Progress);

impl Progress {
    /// Creates an empty progress bar.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the completion in percent; values outside `0..=100` are clamped when rendered.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let indicator = div()
            .h_full()
            .w(relative(self.value.clamp(0., 100.) / 100.))
            .rounded_full()
            .bg(theme.primary);
        let mut root = div()
            .h(px(8.))
            .w_full()
            .overflow_hidden()
            .rounded_full()
            .bg(theme.secondary);
        root.style().refine(&self.style);
        root.child(indicator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_is_stored() {
        assert_eq!(Progress::new().value, 0.);
        assert_eq!(Progress::new().value(42.).value, 42.);
    }
}
