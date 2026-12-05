//! The value math of a [`Slider`](super::Slider): fractions of the track, the pointer position,
//! step snapping, and which thumb a press moves.

use gpui::{Bounds, Pixels, Point};

use super::SliderOrientation;

/// The fraction of the track at `value`: `0` at `min`, `1` at `max`, clamped to `0..=1`. It is
/// `0` when `max` is not larger than `min`.
pub(super) fn fraction(value: f32, min: f32, max: f32) -> f32 {
    if max <= min {
        return 0.;
    }
    ((value - min) / (max - min)).clamp(0., 1.)
}

/// The fraction of the track under `position`, with half a thumb inset at each end
/// (`thumbAlignment="edge"`). A vertical slider has its start at the bottom.
pub(super) fn pointer_fraction(
    position: Point<Pixels>,
    bounds: Bounds<Pixels>,
    orientation: SliderOrientation,
    thumb: Pixels,
) -> f32 {
    let (offset, length) = match orientation {
        SliderOrientation::Horizontal => (position.x - bounds.left(), bounds.size.width),
        SliderOrientation::Vertical => (bounds.bottom() - position.y, bounds.size.height),
    };
    if length <= thumb {
        return 0.;
    }
    ((offset - thumb / 2.) / (length - thumb)).clamp(0., 1.)
}

/// `raw` rounded to the closest step from `min`, clamped to `min..=max`, with the decimals of
/// `step` only. A `step` that is not positive only clamps.
pub(super) fn snap(raw: f32, min: f32, max: f32, step: f32) -> f32 {
    if step <= 0. {
        return raw.clamp(min, max);
    }
    let snapped = (min + ((raw - min) / step).round() * step).clamp(min, max);
    let scale = 10_f32.powi(decimals(step));
    (snapped * scale).round() / scale
}

/// The number of digits after the decimal point of `step`.
fn decimals(step: f32) -> i32 {
    step.to_string()
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len() as i32)
}

/// A move of a thumb by a key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum KeyMove {
    /// By a number of steps, negative toward `min`.
    Steps(f32),
    Min,
    Max,
}

/// The value of a thumb at `value` after a key move, snapped and clamped like a press.
pub(super) fn key_target(value: f32, movement: KeyMove, min: f32, max: f32, step: f32) -> f32 {
    match movement {
        KeyMove::Steps(steps) => snap(value + steps * step, min, max, step),
        KeyMove::Min => min,
        KeyMove::Max => max,
    }
}

/// The index of the thumb closest to `target`. Among stacked thumbs, the last one when
/// `target` is above them, otherwise the first one.
pub(super) fn closest_thumb(values: &[f32], target: f32) -> usize {
    let distance = |value: f32| (value - target).abs();
    let closest = values
        .iter()
        .copied()
        .map(distance)
        .fold(f32::INFINITY, f32::min);
    let tied: Vec<usize> = (0..values.len())
        .filter(|&index| distance(values[index]) == closest)
        .collect();
    match (tied.first(), tied.last()) {
        (Some(_), Some(&last)) if target > values[last] => last,
        (Some(&first), _) => first,
        _ => 0,
    }
}

/// A copy of `values` with the thumb `index` at `target`, kept between its neighbours.
pub(super) fn move_thumb(values: &[f32], index: usize, target: f32) -> Vec<f32> {
    let mut moved = values.to_vec();
    let Some(value) = moved.get_mut(index) else {
        return moved;
    };
    let lower = index
        .checked_sub(1)
        .map_or(f32::NEG_INFINITY, |before| values[before]);
    let upper = values.get(index + 1).copied().unwrap_or(f32::INFINITY);
    *value = target.clamp(lower, upper);
    moved
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    #[test]
    fn fraction_is_clamped_and_zero_for_an_empty_range() {
        assert_eq!(fraction(75., 0., 100.), 0.75);
        assert_eq!(fraction(0.3, 0., 1.), 0.3);
        assert_eq!(fraction(-10., 0., 100.), 0.);
        assert_eq!(fraction(150., 0., 100.), 1.);
        assert_eq!(fraction(5., 10., 10.), 0.);
        assert_eq!(fraction(5., 20., 10.), 0.);
    }

    #[test]
    fn pointer_fraction_keeps_half_a_thumb_at_each_end() {
        let bounds = Bounds::new(point(px(100.), px(50.)), size(px(412.), px(212.)));
        let horizontal = |x: f32| {
            pointer_fraction(
                point(px(x), px(0.)),
                bounds,
                SliderOrientation::Horizontal,
                px(12.),
            )
        };
        assert_eq!(horizontal(106.), 0.);
        assert_eq!(horizontal(506.), 1.);
        assert_eq!(horizontal(306.), 0.5);
        assert_eq!(horizontal(0.), 0.);
        assert_eq!(horizontal(900.), 1.);
        let vertical = |y: f32| {
            pointer_fraction(
                point(px(0.), px(y)),
                bounds,
                SliderOrientation::Vertical,
                px(12.),
            )
        };
        assert_eq!(vertical(256.), 0.);
        assert_eq!(vertical(56.), 1.);
        assert_eq!(vertical(156.), 0.5);
        assert_eq!(vertical(900.), 0.);
        let short = Bounds::new(point(px(0.), px(0.)), size(px(12.), px(12.)));
        let orientations = [SliderOrientation::Horizontal, SliderOrientation::Vertical];
        for orientation in orientations {
            assert_eq!(
                pointer_fraction(point(px(10.), px(2.)), short, orientation, px(12.)),
                0.
            );
        }
    }

    #[test]
    fn snap_rounds_to_the_step_and_clamps() {
        assert_eq!(snap(47., 0., 100., 5.), 45.);
        assert_eq!(snap(48., 0., 100., 5.), 50.);
        assert_eq!(snap(0.28, 0., 1., 0.1), 0.3);
        assert_eq!(snap(0.28, 0., 1., 0.1).to_string(), "0.3");
        assert_eq!(snap(0.71, 0., 1., 0.1).to_string(), "0.7");
        assert_eq!(snap(130., 0., 100., 1.), 100.);
        assert_eq!(snap(-4., 0., 100., 1.), 0.);
        assert_eq!(snap(33.3, 0., 100., 0.), 33.3);
    }

    #[test]
    fn key_target_moves_by_steps_and_to_the_ends() {
        assert_eq!(key_target(0.5, KeyMove::Steps(1.), 0., 1., 0.1), 0.6);
        assert_eq!(key_target(50., KeyMove::Steps(-10.), 0., 100., 5.), 0.);
        assert_eq!(key_target(98., KeyMove::Steps(10.), 0., 100., 1.), 100.);
        assert_eq!(key_target(40., KeyMove::Min, 10., 90., 1.), 10.);
        assert_eq!(key_target(40., KeyMove::Max, 10., 90., 1.), 90.);
    }

    #[test]
    fn closest_thumb_picks_the_nearest_and_breaks_ties_by_direction() {
        assert_eq!(closest_thumb(&[10., 20., 70.], 50.), 2);
        assert_eq!(closest_thumb(&[10., 20., 70.], 14.), 0);
        assert_eq!(closest_thumb(&[50., 50.], 60.), 1);
        assert_eq!(closest_thumb(&[50., 50.], 40.), 0);
    }

    #[test]
    fn move_thumb_stays_between_its_neighbours() {
        assert_eq!(move_thumb(&[10., 20., 70.], 1, 90.), [10., 70., 70.]);
        assert_eq!(move_thumb(&[10., 20., 70.], 1, 0.), [10., 10., 70.]);
        assert_eq!(move_thumb(&[10., 20., 70.], 0, 5.), [5., 20., 70.]);
        assert_eq!(move_thumb(&[10., 20., 70.], 2, 100.), [10., 20., 100.]);
    }
}
