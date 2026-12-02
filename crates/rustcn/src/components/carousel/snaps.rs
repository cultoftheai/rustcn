//! The geometry of a [`Carousel`](super::Carousel) on its axis: the item sizes, the snap
//! points with `align` and the contain rule, and the snap a drag release settles on. All
//! lengths are along the axis of the orientation.

use gpui::{Pixels, px};

use super::CarouselAlign;

/// A drag that moves the track this far or more goes to the neighbor snap.
const SWIPE: Pixels = px(50.);

/// Two snaps closer than this are one snap.
const SAME_SNAP: Pixels = px(1.);

/// The translations at which the carousel stops, for items of share `bases` of the track, in
/// a viewport of length `viewport` with `spacing` before each item. Snaps that would show
/// empty space at either end are clamped, and duplicates dropped (Embla `trimSnaps`).
pub(super) fn snaps(
    bases: &[f32],
    viewport: Pixels,
    spacing: Pixels,
    align: CarouselAlign,
) -> Vec<Pixels> {
    let sizes: Vec<Pixels> = bases
        .iter()
        .map(|basis| (viewport + spacing) * *basis)
        .collect();
    let total = sizes.iter().fold(px(0.), |sum, size| sum + *size);
    let last = (total - spacing - viewport).max(px(0.));
    let mut start = px(0.);
    let mut kept: Vec<Pixels> = Vec::with_capacity(sizes.len());
    for size in sizes {
        let snap = raw_snap(start, size, viewport, spacing, align).clamp(px(0.), last);
        if kept
            .last()
            .is_none_or(|before| (snap - *before).abs() >= SAME_SNAP)
        {
            kept.push(snap);
        }
        start += size;
    }
    kept
}

/// The translation that puts the item starting at `start` and `size` long at `align`.
fn raw_snap(
    start: Pixels,
    size: Pixels,
    viewport: Pixels,
    spacing: Pixels,
    align: CarouselAlign,
) -> Pixels {
    match align {
        CarouselAlign::Start => start,
        CarouselAlign::Center => start + (size - spacing) / 2. - viewport / 2.,
    }
}

/// The snap a drag released at `translation` settles on: the nearest snap, or the neighbor in
/// the direction of the drag when the nearest is `index` and the track moved by `moved` of
/// [`SWIPE`] or more.
pub(super) fn release_target(
    snaps: &[Pixels],
    index: usize,
    translation: Pixels,
    moved: Pixels,
) -> usize {
    let nearest = nearest_snap(snaps, translation);
    if nearest != index || moved.abs() < SWIPE {
        return nearest;
    }
    let last = snaps.len().saturating_sub(1);
    if moved > px(0.) {
        (index + 1).min(last)
    } else {
        index.saturating_sub(1)
    }
}

/// The index of the snap nearest to `translation`, the lower one on a tie.
fn nearest_snap(snaps: &[Pixels], translation: Pixels) -> usize {
    let mut nearest = 0;
    for (index, snap) in snaps.iter().enumerate() {
        if (*snap - translation).abs() < (snaps[nearest] - translation).abs() {
            nearest = index;
        }
    }
    nearest
}

/// `index` limited to the last of `count` snaps.
pub(super) fn clamp_index(index: usize, count: usize) -> usize {
    index.min(count.saturating_sub(1))
}

/// Whether the previous and the next buttons can move from `index` among `count` snaps.
pub(super) fn can_scroll(index: usize, count: usize) -> (bool, bool) {
    let index = clamp_index(index, count);
    (index > 0 && count > 0, index + 1 < count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Item bases, viewport, spacing, align and the expected snaps.
    type Case = (&'static [f32], f32, f32, CarouselAlign, &'static [f32]);

    fn rounded(snaps: Vec<Pixels>) -> Vec<f32> {
        snaps
            .into_iter()
            .map(|snap| (f32::from(snap) * 100.).round() / 100.)
            .collect()
    }

    #[test]
    fn snaps_follow_align_and_trim_at_the_ends() {
        const THIRD: f32 = 1. / 3.;
        let cases: [Case; 6] = [
            (
                &[1.; 5],
                320.,
                16.,
                CarouselAlign::Center,
                &[0., 336., 672., 1008., 1344.],
            ),
            (
                &[THIRD; 5],
                384.,
                16.,
                CarouselAlign::Start,
                &[0., 133.33, 266.67],
            ),
            (
                &[THIRD; 5],
                384.,
                4.,
                CarouselAlign::Center,
                &[0., 129.33, 258.67],
            ),
            (
                &[0.5; 5],
                266.,
                4.,
                CarouselAlign::Start,
                &[0., 135., 270., 405.],
            ),
            (&[0.2; 3], 400., 16., CarouselAlign::Center, &[0.]),
            (&[], 320., 16., CarouselAlign::Center, &[]),
        ];
        for (bases, viewport, spacing, align, expected) in cases {
            let actual = snaps(bases, px(viewport), px(spacing), align);
            assert_eq!(rounded(actual), expected, "{bases:?} {viewport} {align:?}");
        }
    }

    #[test]
    fn release_picks_the_nearest_snap_or_the_neighbor() {
        let snaps = [px(0.), px(336.), px(672.)];
        let cases = [
            (0, 200., 200., 1),
            (0, 100., 100., 1),
            (0, 20., 20., 0),
            (1, 300., -36., 1),
            (1, 280., -56., 0),
            (2, 700., 28., 2),
        ];
        for (index, translation, moved, target) in cases {
            let actual = release_target(&snaps, index, px(translation), px(moved));
            assert_eq!(actual, target, "{index} {translation} {moved}");
        }
    }

    #[test]
    fn can_scroll_at_the_ends() {
        let cases = [
            ((0, 5), (false, true)),
            ((2, 5), (true, true)),
            ((4, 5), (true, false)),
            ((9, 5), (true, false)),
            ((0, 1), (false, false)),
            ((0, 0), (false, false)),
        ];
        for ((index, count), expected) in cases {
            assert_eq!(can_scroll(index, count), expected, "{index} {count}");
        }
    }
}
