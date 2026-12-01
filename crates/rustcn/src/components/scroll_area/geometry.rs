//! The thumb geometry of a [`ScrollArea`](super::ScrollArea) scrollbar: its length and
//! position, the pointer mapping of a drag or a track click, and the wheel edge rule. Every
//! function works on one axis at a time.

use gpui::{Pixels, Point, px};

/// What the area measured on one axis after its last layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct AxisMetrics {
    /// The viewport length on this axis.
    pub viewport: Pixels,
    /// `ScrollHandle::max_offset` on this axis, at least 0.
    pub max_offset: Pixels,
    /// `ScrollHandle::offset` on this axis, from 0 down to `-max_offset`.
    pub offset: Pixels,
}

/// The thumb inside its track: start from the track origin, and length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Thumb {
    pub start: Pixels,
    pub length: Pixels,
}

/// The shortest thumb, so that it stays easy to grab over very long content.
pub(super) const MIN_THUMB_LENGTH: Pixels = px(16.);

/// Differences smaller than this come from pixel snapping.
const TOLERANCE: Pixels = px(0.5);

/// The thumb on a track of length `track`, or None when the content does not overflow: the
/// scrollbar is not shown.
pub(super) fn thumb(metrics: AxisMetrics, track: Pixels) -> Option<Thumb> {
    if metrics.max_offset < TOLERANCE {
        return None;
    }
    let visible = metrics.viewport / (metrics.viewport + metrics.max_offset);
    let length = clamp(track * visible, MIN_THUMB_LENGTH, track);
    let room = track - length;
    let start = clamp(room * (-metrics.offset / metrics.max_offset), px(0.), room);
    Some(Thumb { start, length })
}

/// The scroll offset that puts the thumb start at `thumb_start`, clamped to the track.
pub(super) fn offset_for_thumb_start(
    thumb_start: Pixels,
    thumb: Thumb,
    track: Pixels,
    max_offset: Pixels,
) -> Pixels {
    let room = track - thumb.length;
    if room <= px(0.) {
        return px(0.);
    }
    -(max_offset * (clamp(thumb_start, px(0.), room) / room))
}

/// A click on the track at `pointer` (from the track origin): the offset that centers the
/// thumb on the pointer, or None when the pointer is on the thumb.
pub(super) fn track_click_offset(
    pointer: Pixels,
    thumb: Thumb,
    track: Pixels,
    max_offset: Pixels,
) -> Option<Pixels> {
    let on_thumb = thumb.start <= pointer && pointer <= thumb.start + thumb.length;
    (!on_thumb)
        .then(|| offset_for_thumb_start(pointer - thumb.length / 2., thumb, track, max_offset))
}

/// Whether a wheel `delta` moved the viewport: false when the viewport was already at the edge
/// the delta scrolls towards. `offset_after` already includes the delta (GPUI scrolls first).
pub(super) fn wheel_moved(offset_after: Pixels, max_offset: Pixels, delta: Pixels) -> bool {
    let before = offset_after - delta;
    if delta < px(0.) {
        before > -max_offset + TOLERANCE
    } else if delta > px(0.) {
        before < -TOLERANCE
    } else {
        false
    }
}

/// Whether a wheel `delta` stays in the area instead of going on to the page. A horizontal
/// wheel always stays: a page that scrolls only vertically turns a horizontal delta into a
/// vertical one. A vertical wheel stays while it moves the area on the `vertical` axis.
pub(super) fn keeps_wheel(vertical: AxisMetrics, delta: Point<Pixels>) -> bool {
    delta.x.abs() > delta.y.abs() || wheel_moved(vertical.offset, vertical.max_offset, delta.y)
}

/// Whether two measurements differ by half a pixel or more on any value. Smaller differences
/// come from pixel snapping, and following them would redraw forever.
pub(super) fn changed(previous: AxisMetrics, current: AxisMetrics) -> bool {
    [
        (previous.viewport, current.viewport),
        (previous.max_offset, current.max_offset),
        (previous.offset, current.offset),
    ]
    .into_iter()
    .any(|(previous, current)| (previous - current).abs() >= TOLERANCE)
}

/// `value` raised to `min`, then lowered to `max`: `max` wins when `min > max`.
fn clamp(value: Pixels, min: Pixels, max: Pixels) -> Pixels {
    let raised = if value < min { min } else { value };
    if raised > max { max } else { raised }
}

#[cfg(test)]
mod tests {
    use gpui::point;

    use super::*;

    fn metrics(viewport: f32, max_offset: f32, offset: f32) -> AxisMetrics {
        AxisMetrics {
            viewport: px(viewport),
            max_offset: px(max_offset),
            offset: px(offset),
        }
    }

    fn assert_near(actual: Pixels, expected: f32) {
        assert!(
            (actual - px(expected)).abs() < px(0.01),
            "{actual:?} is not {expected}px"
        );
    }

    #[test]
    fn thumb_is_hidden_without_overflow() {
        assert_eq!(thumb(metrics(200., 0., 0.), px(198.)), None);
        assert_eq!(thumb(metrics(200., 0.3, 0.), px(198.)), None);
        assert!(thumb(metrics(200., 1., 0.), px(198.)).is_some());
    }

    #[test]
    fn thumb_length_is_the_visible_share_with_a_16px_minimum() {
        let fifth = thumb(metrics(200., 800., 0.), px(198.)).expect("thumb");
        assert_near(fifth.length, 39.6);
        let tiny = thumb(metrics(200., 100_000., 0.), px(198.)).expect("thumb");
        assert_eq!(tiny.length, MIN_THUMB_LENGTH);
        let short_track = thumb(metrics(10., 100., 0.), px(8.)).expect("thumb");
        assert_eq!(short_track.length, px(8.));
    }

    #[test]
    fn thumb_start_follows_the_offset() {
        let track = px(198.);
        assert_near(
            thumb(metrics(200., 800., 0.), track).expect("thumb").start,
            0.,
        );
        assert_near(
            thumb(metrics(200., 800., -400.), track)
                .expect("thumb")
                .start,
            79.2,
        );
        assert_near(
            thumb(metrics(200., 800., -800.), track)
                .expect("thumb")
                .start,
            158.4,
        );
        assert_near(
            thumb(metrics(200., 800., -900.), track)
                .expect("thumb")
                .start,
            158.4,
        );
        assert_near(
            thumb(metrics(200., 800., 20.), track).expect("thumb").start,
            0.,
        );
    }

    #[test]
    fn thumb_start_maps_to_offset() {
        let track = px(198.);
        let thumb = thumb(metrics(200., 800., 0.), track).expect("thumb");
        assert_near(
            offset_for_thumb_start(px(79.2), thumb, track, px(800.)),
            -400.,
        );
        assert_near(offset_for_thumb_start(px(-20.), thumb, track, px(800.)), 0.);
        assert_near(
            offset_for_thumb_start(px(500.), thumb, track, px(800.)),
            -800.,
        );
        let full = Thumb {
            start: px(0.),
            length: track,
        };
        assert_eq!(
            offset_for_thumb_start(px(10.), full, track, px(800.)),
            px(0.)
        );
    }

    #[test]
    fn track_click_centers_the_thumb_on_the_pointer() {
        let track = px(198.);
        let thumb = thumb(metrics(200., 800., 0.), track).expect("thumb");
        let middle = track_click_offset(px(99.), thumb, track, px(800.)).expect("offset");
        assert_near(middle, -(99. - 19.8) / 158.4 * 800.);
        let end = track_click_offset(px(195.), thumb, track, px(800.)).expect("offset");
        assert_near(end, -800.);
    }

    #[test]
    fn track_click_on_the_thumb_does_nothing() {
        let track = px(198.);
        let thumb = thumb(metrics(200., 800., 0.), track).expect("thumb");
        assert_eq!(track_click_offset(px(0.), thumb, track, px(800.)), None);
        assert_eq!(track_click_offset(px(20.), thumb, track, px(800.)), None);
        assert_eq!(track_click_offset(px(39.6), thumb, track, px(800.)), None);
    }

    #[test]
    fn wheel_at_the_edge_does_not_count_as_moved() {
        assert!(wheel_moved(px(-50.), px(800.), px(-50.)));
        assert!(!wheel_moved(px(-850.), px(800.), px(-50.)));
        assert!(!wheel_moved(px(50.), px(800.), px(50.)));
        assert!(wheel_moved(px(-750.), px(800.), px(50.)));
        assert!(!wheel_moved(px(-50.), px(0.), px(-50.)));
        assert!(!wheel_moved(px(-400.), px(800.), px(0.)));
    }

    #[test]
    fn horizontal_wheel_stays_in_the_area_even_at_its_edge() {
        let not_scrolling = metrics(50., 0., 0.);
        assert!(keeps_wheel(not_scrolling, point(px(-500.), px(0.))));
        assert!(keeps_wheel(not_scrolling, point(px(500.), px(-2.))));
        let at_bottom = metrics(200., 800., -850.);
        assert!(keeps_wheel(at_bottom, point(px(-60.), px(-50.))));
    }

    #[test]
    fn vertical_wheel_goes_to_the_page_only_at_the_edge() {
        assert!(!keeps_wheel(
            metrics(50., 0., -50.),
            point(px(3.), px(-50.))
        ));
        assert!(!keeps_wheel(
            metrics(200., 800., -850.),
            point(px(0.), px(-50.))
        ));
        assert!(keeps_wheel(
            metrics(200., 800., -50.),
            point(px(0.), px(-50.))
        ));
    }

    #[test]
    fn sub_pixel_changes_do_not_redraw() {
        let base = metrics(200., 800., -100.);
        let nudges = [
            (metrics(200.2, 800., -100.), metrics(201., 800., -100.)),
            (metrics(200., 800.2, -100.), metrics(200., 801., -100.)),
            (metrics(200., 800., -100.2), metrics(200., 800., -101.)),
        ];
        for (snapped, moved) in nudges {
            assert!(!changed(base, snapped), "{snapped:?}");
            assert!(changed(base, moved), "{moved:?}");
        }
    }
}
