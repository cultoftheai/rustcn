//! The scales and the layout of a [`BarChart`](super::BarChart) and an
//! [`AreaChart`](super::AreaChart), ported from Recharts: the value ticks, the category
//! positions, the stacks, the bar slots in a category band, the bar rectangles, the visible x
//! axis labels, the pointer mapping and the tooltip position.

use gpui::{Bounds, Pixels, Point, Size, StyleRefinement, bounds, point, px, size};

/// The number of value ticks of the hidden value axis (Recharts `tickCount`).
const TICK_COUNT: usize = 5;

/// The space between the tooltip and its anchor (Recharts `offset`).
const TOOLTIP_OFFSET: Pixels = px(10.);

/// The gap between two bars of one category (Recharts `barGap`).
const BAR_GAP: f32 = 4.;

/// The gap on each side of the bars of a category, as a part of the band (`barCategoryGap`).
const CATEGORY_GAP: f32 = 0.1;

/// How the categories sit along the x axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CategoryScale {
    /// One band per category, as for bars (d3 `scaleBand`).
    Band,
    /// One point per category, from the left to the right edge of the plot, as for areas
    /// (d3 `scalePoint`).
    Point,
}

/// The five value ticks from 0 up to a round number at or above `max`, like
/// `getNiceTickValues([0, max], 5, true)` of recharts-scale. The last tick is the domain max.
pub(super) fn nice_ticks(max: f64) -> Vec<f64> {
    if max <= 0. || !max.is_finite() {
        return (0..TICK_COUNT).map(|tick| tick as f64).collect();
    }
    let rough = max / (TICK_COUNT - 1) as f64;
    let mut correction = 0.;
    loop {
        let step = format_step(rough, correction);
        let up = round(max / step).ceil();
        if up + 1. <= TICK_COUNT as f64 {
            return (0..TICK_COUNT)
                .map(|tick| round(tick as f64 * step))
                .collect();
        }
        correction += 1.;
    }
}

/// A round step close to `rough` (recharts-scale `getFormatStep`), `correction` steps above.
fn format_step(rough: f64, correction: f64) -> f64 {
    let digits = rough.log10().floor() + 1.;
    let magnitude = 10f64.powf(digits);
    let scale = if digits != 1. { 0.05 } else { 0.1 };
    (round(rough / magnitude / scale).ceil() + correction) * scale * magnitude
}

/// Rounds to 10 decimals, which removes the error of the binary floating point.
fn round(value: f64) -> f64 {
    (value * 1e10).round() / 1e10
}

/// The offset in the band and the width of each of `bars` bars of one category, like Recharts
/// `getBarPosition` with `barCategoryGap="10%"` and `barGap={4}`.
pub(super) fn bar_slots(band: f32, bars: usize) -> Vec<(f32, f32)> {
    if bars == 0 {
        return Vec::new();
    }
    let offset = band * CATEGORY_GAP;
    let gaps = (bars - 1) as f32;
    let gap = if band - 2. * offset - gaps * BAR_GAP <= 0. {
        0.
    } else {
        BAR_GAP
    };
    let mut width = (band - 2. * offset - gaps * gap) / bars as f32;
    if width > 1. {
        width = width.trunc();
    }
    (0..bars)
        .map(|index| (offset + (width + gap) * index as f32, width))
        .collect()
}

/// The x of the category `index` of `rows`: the center of its band, or its point. A single
/// point sits in the middle.
pub(super) fn category_x(
    scale: CategoryScale,
    plot: Bounds<Pixels>,
    rows: usize,
    index: usize,
) -> Pixels {
    let fraction = match scale {
        CategoryScale::Band => (index as f32 + 0.5) / rows as f32,
        CategoryScale::Point if rows < 2 => 0.5,
        CategoryScale::Point => index as f32 / (rows - 1) as f32,
    };
    plot.left() + plot.size.width * fraction
}

/// The category under the pointer at `x`: its band, or the nearest point. None outside the
/// plot.
pub(super) fn category_at(
    scale: CategoryScale,
    x: Pixels,
    plot: Bounds<Pixels>,
    rows: usize,
) -> Option<usize> {
    match scale {
        CategoryScale::Band => band_index(x, plot, rows),
        CategoryScale::Point => point_index(x, plot, rows),
    }
}

/// The nearest point to the pointer at `x`, or None outside the plot.
fn point_index(x: Pixels, plot: Bounds<Pixels>, rows: usize) -> Option<usize> {
    if rows == 0 || x < plot.left() || x > plot.right() {
        return None;
    }
    let step = plot.size.width / rows.saturating_sub(1).max(1) as f32;
    let index = ((x - plot.left()) / step).round() as usize;
    Some(index.min(rows - 1))
}

/// The cursor at the category `index`: its whole band, or a 1px line on its point.
pub(super) fn cursor_bounds(
    scale: CategoryScale,
    plot: Bounds<Pixels>,
    rows: usize,
    index: usize,
) -> Bounds<Pixels> {
    match scale {
        CategoryScale::Band => {
            let band = plot.size.width / rows.max(1) as f32;
            bounds(
                point(plot.left() + band * index as f32, plot.top()),
                size(band, plot.size.height),
            )
        }
        CategoryScale::Point => {
            let x = category_x(scale, plot, rows, index);
            bounds(
                point(x - px(0.5), plot.top()),
                size(px(1.), plot.size.height),
            )
        }
    }
}

/// The bottom and the top of every series at every row, from `values[series][row]`, like
/// d3 `stack` with `stackOffsetNone`: a series sits on the last series before it with the
/// same stack id. A series without a stack id stands on 0.
pub(super) fn stack_extents(
    values: &[Vec<f64>],
    stack_ids: &[Option<&str>],
) -> Vec<Vec<(f64, f64)>> {
    let mut extents: Vec<Vec<(f64, f64)>> = Vec::with_capacity(values.len());
    for (index, series) in values.iter().enumerate() {
        let below = stack_ids[index].and_then(|id| {
            (0..index)
                .rev()
                .find(|before| stack_ids[*before] == Some(id))
        });
        let rows = series
            .iter()
            .enumerate()
            .map(|(row, value)| {
                let bottom = below.map_or(0., |before| extents[before][row].1);
                (bottom, bottom + value)
            })
            .collect();
        extents.push(rows);
    }
    extents
}

/// The y of `value`, with 0 on the plot bottom and `domain_max` on the plot top.
pub(super) fn value_y(plot: Bounds<Pixels>, value: f64, domain_max: f64) -> Pixels {
    if domain_max <= 0. {
        return plot.bottom();
    }
    plot.bottom() - plot.size.height * (value / domain_max) as f32
}

/// The category under the pointer at `x`, or None outside the plot.
fn band_index(x: Pixels, plot: Bounds<Pixels>, rows: usize) -> Option<usize> {
    if rows == 0 || x < plot.left() || x > plot.right() {
        return None;
    }
    let band = plot.size.width / rows as f32;
    let index = ((x - plot.left()) / band).floor().max(0.) as usize;
    Some(index.min(rows - 1))
}

/// The rectangle of a bar of the category `index` in its `slot`, standing on the plot bottom,
/// or None when the value is not above 0.
pub(super) fn bar_bounds(
    plot: Bounds<Pixels>,
    index: usize,
    band: f32,
    slot: (f32, f32),
    value: f64,
    domain_max: f64,
) -> Option<Bounds<Pixels>> {
    if value <= 0. || domain_max <= 0. {
        return None;
    }
    let height = plot.size.height * (value / domain_max) as f32;
    let x = plot.left() + px(band * index as f32 + slot.0);
    Some(bounds(
        point(x, plot.bottom() - height),
        size(px(slot.1), height),
    ))
}

/// The corner radius of a bar, at most half its width and half its height.
pub(super) fn corner_radius(radius: Pixels, bar: Size<Pixels>) -> Pixels {
    radius.min(bar.width / 2.).min(bar.height / 2.)
}

/// The y of the grid line of each tick, from the plot bottom (0) to the plot top (the last tick).
pub(super) fn grid_ys(plot: Bounds<Pixels>, ticks: &[f64]) -> Vec<Pixels> {
    let domain_max = ticks.last().copied().unwrap_or(0.);
    if domain_max <= 0. {
        return Vec::new();
    }
    ticks
        .iter()
        .map(|tick| plot.bottom() - plot.size.height * (tick / domain_max) as f32)
        .collect()
}

/// The index and the x of each label that is shown, in order, like Recharts `getTicksEnd`
/// (`interval="preserveEnd"`): from the last label to the first, a label is shown when it fits
/// between `start` and `end`, and the next one must end `min_gap` before it.
pub(super) fn visible_ticks(
    centers: &[f32],
    widths: &[f32],
    start: f32,
    end: f32,
    min_gap: f32,
) -> Vec<(usize, f32)> {
    let mut end = end;
    let mut shown = Vec::new();
    let last = centers.len().saturating_sub(1);
    for index in (0..centers.len()).rev() {
        let half = widths[index] / 2.;
        let overflow = centers[index] + half - end;
        let x = if index == last && overflow > 0. {
            centers[index] - overflow
        } else {
            centers[index]
        };
        if x - half >= start && x + half <= end {
            end = x - (half + min_gap);
            shown.push((index, x));
        }
    }
    shown.reverse();
    shown
}

/// The top left corner of a tooltip of `size`, 10px right of and below `anchor`, flipped to
/// the other side on each axis where it would leave the plot, like Recharts
/// `getTooltipTranslateXY`.
pub(super) fn tooltip_origin(
    anchor: Point<Pixels>,
    size: Size<Pixels>,
    plot: Bounds<Pixels>,
) -> Point<Pixels> {
    point(
        axis_origin(anchor.x, size.width, plot.left(), plot.right()),
        axis_origin(anchor.y, size.height, plot.top(), plot.bottom()),
    )
}

/// The tooltip start on one axis.
fn axis_origin(anchor: Pixels, length: Pixels, start: Pixels, end: Pixels) -> Pixels {
    let positive = anchor + TOOLTIP_OFFSET;
    if positive + length > end {
        (anchor - length - TOOLTIP_OFFSET).max(start)
    } else {
        positive.max(start)
    }
}

/// The height of a chart container: None when the user style sets a height, else 9/16 of the
/// measured width (`aspect-video`), or 0 before the width is known.
pub(super) fn container_height(style: &StyleRefinement, width: Option<Pixels>) -> Option<Pixels> {
    if style.size.height.is_some() {
        return None;
    }
    Some(width.map_or(px(0.), |width| width * (9. / 16.)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Styled;

    fn plot() -> Bounds<Pixels> {
        bounds(point(px(10.), px(20.)), size(px(300.), px(200.)))
    }

    #[test]
    fn nice_ticks_match_recharts() {
        let cases: [(f64, [f64; 5]); 6] = [
            (305., [0., 80., 160., 240., 320.]),
            (454., [0., 150., 300., 450., 600.]),
            (420., [0., 150., 300., 450., 600.]),
            (10., [0., 3., 6., 9., 12.]),
            (1., [0., 0.25, 0.5, 0.75, 1.]),
            (0., [0., 1., 2., 3., 4.]),
        ];
        for (max, ticks) in cases {
            assert_eq!(nice_ticks(max), ticks.to_vec(), "{max}");
        }
    }

    #[test]
    fn bar_slots_follow_recharts_gaps() {
        assert_eq!(bar_slots(100., 2), vec![(10., 38.), (52., 38.)]);
        assert_eq!(bar_slots(100., 1), vec![(10., 80.)]);
        assert_eq!(bar_slots(5., 2), vec![(0.5, 2.), (2.5, 2.)]);
        let slots = bar_slots(77., 2);
        assert_eq!(slots.len(), 2);
        assert!((slots[0].0 - 7.7).abs() < 1e-4 && slots[0].1 == 28.);
        assert!((slots[1].0 - 39.7).abs() < 1e-4 && slots[1].1 == 28.);
    }

    #[test]
    fn bar_bounds_scale_values_to_the_plot() {
        let bar = bar_bounds(plot(), 1, 50., (5., 40.), 80., 320.).unwrap();
        assert_eq!(
            bar,
            bounds(point(px(65.), px(170.)), size(px(40.), px(50.)))
        );
        assert_eq!(bar_bounds(plot(), 0, 50., (5., 40.), 0., 320.), None);
        assert_eq!(bar_bounds(plot(), 0, 50., (5., 40.), -3., 320.), None);
    }

    #[test]
    fn corner_radius_is_clamped_to_half_the_bar() {
        assert_eq!(corner_radius(px(4.), size(px(20.), px(100.))), px(4.));
        assert_eq!(corner_radius(px(4.), size(px(6.), px(100.))), px(3.));
        assert_eq!(corner_radius(px(4.), size(px(20.), px(2.))), px(1.));
        assert_eq!(corner_radius(px(0.), size(px(20.), px(100.))), px(0.));
    }

    #[test]
    fn grid_lines_sit_on_the_ticks() {
        assert_eq!(
            grid_ys(plot(), &[0., 80., 160., 240., 320.]),
            vec![px(220.), px(170.), px(120.), px(70.), px(20.)]
        );
        assert!(grid_ys(plot(), &[]).is_empty());
    }

    #[test]
    fn band_index_maps_pointer_to_category() {
        assert_eq!(band_index(px(10.), plot(), 3), Some(0));
        assert_eq!(band_index(px(159.), plot(), 3), Some(1));
        assert_eq!(band_index(px(310.), plot(), 3), Some(2));
        assert_eq!(band_index(px(9.), plot(), 3), None);
        assert_eq!(band_index(px(311.), plot(), 3), None);
        assert_eq!(band_index(px(100.), plot(), 0), None);
    }

    #[test]
    fn categories_sit_on_bands_or_points() {
        let x = |scale, rows, index| category_x(scale, plot(), rows, index);
        assert_eq!(x(CategoryScale::Band, 3, 0), px(60.));
        assert_eq!(x(CategoryScale::Band, 3, 2), px(260.));
        assert_eq!(x(CategoryScale::Point, 3, 0), px(10.));
        assert_eq!(x(CategoryScale::Point, 3, 1), px(160.));
        assert_eq!(x(CategoryScale::Point, 3, 2), px(310.));
        assert_eq!(x(CategoryScale::Point, 1, 0), px(160.));
    }

    #[test]
    fn point_scale_maps_pointer_to_nearest_point() {
        let at = |x: f32, rows| category_at(CategoryScale::Point, px(x), plot(), rows);
        assert_eq!(at(10., 3), Some(0));
        assert_eq!(at(84., 3), Some(0));
        assert_eq!(at(86., 3), Some(1));
        assert_eq!(at(310., 3), Some(2));
        assert_eq!(at(150., 1), Some(0));
        assert_eq!(at(9., 3), None);
        assert_eq!(at(311., 3), None);
        assert_eq!(at(100., 0), None);
        assert_eq!(
            category_at(CategoryScale::Band, px(86.), plot(), 3),
            Some(0)
        );
    }

    #[test]
    fn cursor_covers_the_band_or_the_point() {
        assert_eq!(
            cursor_bounds(CategoryScale::Band, plot(), 3, 1),
            bounds(point(px(110.), px(20.)), size(px(100.), px(200.)))
        );
        assert_eq!(
            cursor_bounds(CategoryScale::Point, plot(), 3, 1),
            bounds(point(px(159.5), px(20.)), size(px(1.), px(200.)))
        );
    }

    #[test]
    fn stacked_series_sit_on_the_series_before() {
        let values = [
            vec![150., 180.],
            vec![222., 97.],
            vec![5., 6.],
            vec![1., 2.],
        ];
        let extents = stack_extents(&values, &[Some("a"), Some("a"), None, Some("b")]);
        assert_eq!(extents[0], vec![(0., 150.), (0., 180.)]);
        assert_eq!(extents[1], vec![(150., 372.), (180., 277.)]);
        assert_eq!(extents[2], vec![(0., 5.), (0., 6.)]);
        assert_eq!(extents[3], vec![(0., 1.), (0., 2.)]);
    }

    #[test]
    fn values_map_from_bottom_to_top() {
        assert_eq!(value_y(plot(), 0., 320.), px(220.));
        assert_eq!(value_y(plot(), 80., 320.), px(170.));
        assert_eq!(value_y(plot(), 320., 320.), px(20.));
        assert_eq!(value_y(plot(), 5., 0.), px(220.));
    }

    #[test]
    fn visible_ticks_preserve_end_and_gap() {
        let centers = [25., 75., 125., 175.];
        let widths = [20.; 4];
        assert_eq!(
            visible_ticks(&centers, &widths, 0., 200., 5.),
            vec![(0, 25.), (1, 75.), (2, 125.), (3, 175.)]
        );
        assert_eq!(
            visible_ticks(&centers, &widths, 0., 200., 40.),
            vec![(1, 75.), (3, 175.)]
        );
        assert_eq!(
            visible_ticks(&centers, &[20., 20., 20., 60.], 0., 200., 5.),
            vec![(0, 25.), (1, 75.), (2, 125.), (3, 170.)]
        );
        assert_eq!(
            visible_ticks(&[5., 75.], &[20., 20.], 0., 200., 5.),
            vec![(1, 75.)]
        );
    }

    #[test]
    fn tooltip_origin_flips_inside_the_plot() {
        let tooltip = size(px(100.), px(50.));
        assert_eq!(
            tooltip_origin(point(px(50.), px(60.)), tooltip, plot()),
            point(px(60.), px(70.))
        );
        assert_eq!(
            tooltip_origin(point(px(250.), px(60.)), tooltip, plot()),
            point(px(140.), px(70.))
        );
        assert_eq!(
            tooltip_origin(point(px(50.), px(200.)), tooltip, plot()),
            point(px(60.), px(140.))
        );
        assert_eq!(
            tooltip_origin(point(px(50.), px(60.)), size(px(400.), px(50.)), plot()),
            point(px(10.), px(70.))
        );
    }

    #[test]
    fn container_height_follows_width_unless_height_is_set() {
        let style = StyleRefinement::default();
        assert_eq!(container_height(&style, None), Some(px(0.)));
        assert_eq!(container_height(&style, Some(px(640.))), Some(px(360.)));
        let mut sized = gpui::div().h(px(250.));
        assert_eq!(container_height(sized.style(), Some(px(640.))), None);
    }
}
