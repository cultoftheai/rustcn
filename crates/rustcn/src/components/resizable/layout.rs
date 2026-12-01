//! The sizes of the panels of a [`ResizablePanelGroup`](super::ResizablePanelGroup), and how a
//! drag changes them.

use gpui::{Bounds, Pixels, Point};

use super::ResizableOrientation;

/// The size of each panel of a group, in percent of the group, kept while the group is in the
/// element tree.
#[derive(Default)]
pub(super) struct Layout {
    pub(super) sizes: Vec<f32>,
}

impl Layout {
    /// Starts from the default sizes on the first render and when the number of panels
    /// changes. Otherwise the sizes of the last drag are kept.
    pub(super) fn sync(&mut self, defaults: &[Option<f32>]) {
        if self.sizes.len() != defaults.len() {
            self.sizes = initial_sizes(defaults);
        }
    }

    /// Moves the boundary after the panel `before` to `boundary` percent. Returns whether a
    /// size changed.
    pub(super) fn move_boundary(&mut self, before: usize, boundary: f32) -> bool {
        let sizes = resize(&self.sizes, before, boundary);
        let changed = sizes != self.sizes;
        self.sizes = sizes;
        changed
    }
}

/// The starting sizes: the given percents, clamped to `0..=100`, and an equal share of the
/// rest for each panel without one, scaled so that they add up to 100.
pub(super) fn initial_sizes(defaults: &[Option<f32>]) -> Vec<f32> {
    let given: f32 = defaults
        .iter()
        .flatten()
        .map(|size| size.clamp(0., 100.))
        .sum();
    let missing = defaults.iter().filter(|size| size.is_none()).count();
    let rest = (100. - given).max(0.);
    let sizes = defaults
        .iter()
        .map(|size| size.map_or_else(|| rest / missing as f32, |size| size.clamp(0., 100.)))
        .collect();
    scaled_to_100(sizes)
}

/// Scales sizes so that they add up to 100. Sizes that add up to 0 become equal shares.
fn scaled_to_100(sizes: Vec<f32>) -> Vec<f32> {
    let total: f32 = sizes.iter().sum();
    if total <= 0. {
        let count = sizes.len();
        return vec![100. / count as f32; count];
    }
    sizes.into_iter().map(|size| size * 100. / total).collect()
}

/// The index of the panel before a handle that follows `panels_before` panels, when a panel is
/// on both sides of it.
pub(super) fn handle_target(panels_before: usize, panel_count: usize) -> Option<usize> {
    (panels_before >= 1 && panels_before < panel_count).then(|| panels_before - 1)
}

/// The pointer offset from the start of the group along its axis, in percent of the group
/// length, clamped to `0..=100`.
pub(super) fn boundary(
    position: Point<Pixels>,
    bounds: Bounds<Pixels>,
    orientation: ResizableOrientation,
) -> f32 {
    let (offset, length) = match orientation {
        ResizableOrientation::Horizontal => (position.x - bounds.left(), bounds.size.width),
        ResizableOrientation::Vertical => (position.y - bounds.top(), bounds.size.height),
    };
    if length <= Pixels::ZERO {
        return 0.;
    }
    (offset / length * 100.).clamp(0., 100.)
}

/// The sizes after the boundary between the panels `before` and `before + 1` moved to
/// `boundary` percent. Only those two panels change, and their total stays the same.
pub(super) fn resize(sizes: &[f32], before: usize, boundary: f32) -> Vec<f32> {
    if before + 1 >= sizes.len() {
        return sizes.to_vec();
    }
    let start: f32 = sizes[..before].iter().sum();
    let pair = sizes[before] + sizes[before + 1];
    let new_before = (boundary - start).clamp(0., pair);
    let mut sizes = sizes.to_vec();
    sizes[before] = new_before;
    sizes[before + 1] = pair - new_before;
    sizes
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    #[test]
    fn initial_sizes_split_the_rest_equally() {
        let cases: [(&[Option<f32>], &[f32]); 5] = [
            (&[Some(25.), Some(75.)], &[25., 75.]),
            (&[None, None], &[50., 50.]),
            (&[Some(50.), None, None], &[50., 25., 25.]),
            (&[Some(30.), Some(30.)], &[50., 50.]),
            (&[Some(0.), Some(0.)], &[50., 50.]),
        ];
        for (defaults, expected) in cases {
            assert_eq!(initial_sizes(defaults), expected, "{defaults:?}");
        }
    }

    #[test]
    fn resize_moves_the_boundary_between_two_panels() {
        assert_eq!(resize(&[25., 75.], 0, 40.), [40., 60.]);
        assert_eq!(resize(&[20., 30., 50.], 1, 60.), [20., 40., 40.]);
        assert_eq!(resize(&[20., 30., 50.], 1, 5.), [20., 0., 80.]);
        assert_eq!(resize(&[20., 30., 50.], 1, 100.), [20., 80., 0.]);
        assert_eq!(resize(&[25., 75.], 1, 40.), [25., 75.]);
    }

    #[test]
    fn boundary_is_the_pointer_offset_in_percent() {
        let bounds = Bounds::new(point(px(100.), px(50.)), size(px(400.), px(200.)));
        let cases = [
            (
                point(px(200.), px(0.)),
                ResizableOrientation::Horizontal,
                25.,
            ),
            (point(px(0.), px(0.)), ResizableOrientation::Horizontal, 0.),
            (
                point(px(900.), px(0.)),
                ResizableOrientation::Horizontal,
                100.,
            ),
            (point(px(0.), px(100.)), ResizableOrientation::Vertical, 25.),
            (point(px(0.), px(0.)), ResizableOrientation::Vertical, 0.),
            (
                point(px(0.), px(900.)),
                ResizableOrientation::Vertical,
                100.,
            ),
        ];
        for (position, orientation, expected) in cases {
            assert_eq!(
                boundary(position, bounds, orientation),
                expected,
                "{position:?}"
            );
        }
        let empty = Bounds::new(point(px(0.), px(0.)), size(px(0.), px(0.)));
        assert_eq!(
            boundary(
                point(px(10.), px(10.)),
                empty,
                ResizableOrientation::Horizontal
            ),
            0.
        );
    }

    #[test]
    fn handle_target_needs_a_panel_on_both_sides() {
        assert_eq!(handle_target(0, 2), None);
        assert_eq!(handle_target(1, 2), Some(0));
        assert_eq!(handle_target(2, 2), None);
        assert_eq!(handle_target(2, 3), Some(1));
    }

    #[test]
    fn sync_keeps_sizes_until_the_panel_count_changes() {
        let mut layout = Layout::default();
        layout.sync(&[Some(25.), Some(75.)]);
        assert_eq!(layout.sizes, [25., 75.]);
        assert!(layout.move_boundary(0, 40.));
        layout.sync(&[Some(25.), Some(75.)]);
        assert_eq!(layout.sizes, [40., 60.]);
        layout.sync(&[None, None, None]);
        assert_eq!(layout.sizes.len(), 3);
        assert!(
            layout
                .sizes
                .iter()
                .all(|size| (size - 100. / 3.).abs() < 1e-4)
        );
    }
}
