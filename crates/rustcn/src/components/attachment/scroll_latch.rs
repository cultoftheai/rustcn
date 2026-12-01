//! The axis lock of an [`AttachmentGroup`](super::AttachmentGroup) scroll gesture.

use std::time::{Duration, Instant};

use gpui::{Pixels, Point, TouchPhase};

/// The pause after which the next wheel event starts a new gesture. Trackpad events, momentum
/// included, come every few milliseconds while a gesture lasts.
const GESTURE_GAP: Duration = Duration::from_millis(150);

/// The direction a scroll gesture moves in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Horizontal,
    Vertical,
}

/// Locks a trackpad gesture to the axis of its first movement, like a browser does: a
/// horizontal swipe over the group scrolls only the group, a vertical one only the page.
/// The lock lasts until the gesture ends and its momentum stops. A mouse wheel has no
/// gestures, so each of its events goes by its own direction.
#[derive(Default)]
pub(super) struct ScrollLatch {
    axis: Option<Axis>,
    last_event: Option<Instant>,
}

impl ScrollLatch {
    /// The axis of the gesture that the event with `phase` and `delta` belongs to. `precise`
    /// is true for trackpad deltas in pixels, false for mouse wheel lines.
    pub(super) fn axis(
        &mut self,
        phase: TouchPhase,
        delta: Point<Pixels>,
        precise: bool,
        now: Instant,
    ) -> Axis {
        let paused = self
            .last_event
            .is_none_or(|last| now.duration_since(last) > GESTURE_GAP);
        self.last_event = Some(now);
        if !precise || matches!(phase, TouchPhase::Started) || paused {
            self.axis = None;
        }
        if self.axis.is_none() && (delta.x != Pixels::ZERO || delta.y != Pixels::ZERO) && precise {
            self.axis = Some(dominant(delta));
        }
        self.axis.unwrap_or_else(|| dominant(delta))
    }
}

fn dominant(delta: Point<Pixels>) -> Axis {
    if delta.x.abs() > delta.y.abs() {
        Axis::Horizontal
    } else {
        Axis::Vertical
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px};

    use super::*;

    fn moved(latch: &mut ScrollLatch, x: f32, y: f32, at: Instant) -> Axis {
        latch.axis(TouchPhase::Moved, point(px(x), px(y)), true, at)
    }

    #[test]
    fn gesture_keeps_the_axis_of_its_first_movement() {
        let start = Instant::now();
        let mut latch = ScrollLatch::default();
        let step = |n: u64| start + Duration::from_millis(10 * n);
        assert_eq!(
            latch.axis(TouchPhase::Started, point(px(0.), px(0.)), true, step(0)),
            Axis::Vertical
        );
        assert_eq!(moved(&mut latch, -8., 1., step(1)), Axis::Horizontal);
        assert_eq!(moved(&mut latch, -1., 6., step(2)), Axis::Horizontal);
        assert_eq!(
            latch.axis(TouchPhase::Ended, point(px(0.), px(0.)), true, step(3)),
            Axis::Horizontal
        );
        assert_eq!(moved(&mut latch, 0., 4., step(4)), Axis::Horizontal);
    }

    #[test]
    fn new_gesture_or_pause_unlocks_the_axis() {
        let start = Instant::now();
        let mut latch = ScrollLatch::default();
        assert_eq!(moved(&mut latch, -8., 0., start), Axis::Horizontal);
        let started = latch.axis(
            TouchPhase::Started,
            point(px(1.), px(-9.)),
            true,
            start + Duration::from_millis(10),
        );
        assert_eq!(started, Axis::Vertical);
        let after_pause = moved(&mut latch, -8., 1., start + Duration::from_millis(500));
        assert_eq!(after_pause, Axis::Horizontal);
    }

    #[test]
    fn mouse_wheel_events_go_by_their_own_direction() {
        let start = Instant::now();
        let mut latch = ScrollLatch::default();
        assert_eq!(
            latch.axis(TouchPhase::Moved, point(px(-20.), px(0.)), false, start),
            Axis::Horizontal
        );
        assert_eq!(
            latch.axis(TouchPhase::Moved, point(px(0.), px(-20.)), false, start),
            Axis::Vertical
        );
    }
}
