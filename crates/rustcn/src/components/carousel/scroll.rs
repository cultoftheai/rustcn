//! The keyed state of one [`Carousel`](super::Carousel): its focus, its measured viewport,
//! the motion of the track between two snaps and the drag of the slides.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, ElementId, Entity, FocusHandle, Pixels, Window, px};

use super::{
    Side,
    snaps::{clamp_index, release_target},
};

/// How long the track takes to move to a new snap.
const DURATION: Duration = Duration::from_millis(300);

/// Two wheel events closer in time than this belong to the same gesture.
const WHEEL_PAUSE: Duration = Duration::from_millis(200);

/// A wheel gesture that moves this far along the axis steps to the neighbor snap.
const WHEEL_STEP: Pixels = px(20.);

/// What a carousel keeps between renders.
pub(super) struct CarouselState {
    focus: FocusHandle,
    viewport: Rc<Cell<Option<Pixels>>>,
    shown_viewport: Option<Pixels>,
    motion: Motion,
    drag: Option<Drag>,
    wheel: Option<Wheel>,
}

/// A move of the track from the translation `from` to the snap `to_index`.
#[derive(Clone, Copy, Debug)]
struct Motion {
    from: Pixels,
    to_index: usize,
    started: Instant,
}

/// A press on the viewport: the pointer and the translation at the press, and the translation
/// the pointer has dragged the track to since. Positions are along the axis.
#[derive(Clone, Copy, Debug)]
struct Drag {
    pointer: Pixels,
    from: Pixels,
    translation: Pixels,
}

/// The wheel gesture in progress: how far it moved along the axis, whether it already
/// stepped, and when its last event came.
#[derive(Clone, Copy, Debug)]
struct Wheel {
    moved: Pixels,
    stepped: bool,
    last: Instant,
}

/// What one render of a carousel shows.
pub(super) struct Scroll {
    pub state: Entity<CarouselState>,
    pub focus: FocusHandle,
    pub viewport: Rc<Cell<Option<Pixels>>>,
    /// The snap points, empty until the viewport is measured.
    pub snaps: Vec<Pixels>,
    /// The number of snaps, or the number of items until the viewport is measured.
    pub count: usize,
    /// The index the caller passed, limited to the last snap.
    pub index: usize,
    pub translation: Pixels,
}

impl Motion {
    fn at_rest(index: usize, snaps: &[Pixels]) -> Self {
        Self {
            from: snap_at(snaps, index),
            to_index: index,
            started: Instant::now()
                .checked_sub(DURATION)
                .unwrap_or_else(Instant::now),
        }
    }

    fn translation(&self, snaps: &[Pixels]) -> Pixels {
        translation(
            self.from,
            snap_at(snaps, self.to_index),
            self.started.elapsed(),
        )
    }

    fn running(&self) -> bool {
        self.started.elapsed() < DURATION
    }
}

impl Wheel {
    /// The gesture after an event that moved `delta` at `now`, and the side to step to: once
    /// per gesture, when it has moved [`WHEEL_STEP`] or more. A trackpad start or a pause of
    /// [`WHEEL_PAUSE`] starts a new gesture.
    fn after(
        previous: Option<Self>,
        delta: Pixels,
        started: bool,
        now: Instant,
    ) -> (Self, Option<Side>) {
        let gesture = previous
            .filter(|wheel| !started && now.saturating_duration_since(wheel.last) < WHEEL_PAUSE)
            .unwrap_or(Self {
                moved: px(0.),
                stepped: false,
                last: now,
            });
        let moved = gesture.moved + delta;
        let step = (!gesture.stepped && moved.abs() >= WHEEL_STEP).then_some(if moved < px(0.) {
            Side::Next
        } else {
            Side::Previous
        });
        let wheel = Self {
            moved,
            stepped: gesture.stepped || step.is_some(),
            last: now,
        };
        (wheel, step)
    }
}

impl Drag {
    fn moved(&self) -> Pixels {
        self.translation - self.from
    }
}

impl CarouselState {
    fn new(index: usize, cx: &mut App) -> Self {
        Self {
            focus: cx.focus_handle(),
            viewport: Rc::default(),
            shown_viewport: None,
            motion: Motion::at_rest(index, &[]),
            drag: None,
            wheel: None,
        }
    }

    /// The translation shown now: the dragged one during a drag, else the motion's.
    fn shown(&self, snaps: &[Pixels]) -> Pixels {
        match self.drag {
            Some(drag) if drag.moved() != px(0.) => drag.translation,
            _ => self.motion.translation(snaps),
        }
    }

    /// Follows the index and the measured viewport: a new index starts a motion from the
    /// translation shown, a new viewport length jumps to the snap of the index.
    fn follow(&mut self, index: usize, viewport: Pixels, snaps: &[Pixels]) {
        if self.shown_viewport != Some(viewport) {
            self.shown_viewport = Some(viewport);
            self.motion = Motion::at_rest(index, snaps);
        } else if self.motion.to_index != index {
            self.motion = Motion {
                from: self.shown(snaps),
                to_index: index,
                started: Instant::now(),
            };
        }
    }

    /// Records a press at `pointer`, from the translation shown.
    pub(super) fn press(&mut self, pointer: Pixels, snaps: &[Pixels]) {
        let from = self.shown(snaps);
        self.drag = Some(Drag {
            pointer,
            from,
            translation: from,
        });
    }

    /// Moves the track with the pointer, within the first and the last snap.
    pub(super) fn drag_to(&mut self, pointer: Pixels, snaps: &[Pixels]) {
        let (Some(drag), Some(first), Some(last)) = (&mut self.drag, snaps.first(), snaps.last())
        else {
            return;
        };
        drag.translation = (drag.from - (pointer - drag.pointer)).clamp(*first, *last);
    }

    /// Ends a drag: the track eases to the snap the release picks, which is returned. A press
    /// that did not move the track changes nothing and returns None.
    pub(super) fn release(&mut self, index: usize, snaps: &[Pixels]) -> Option<usize> {
        let drag = self.drag.take()?;
        if drag.moved() == px(0.) || snaps.is_empty() {
            return None;
        }
        let target = release_target(snaps, index, drag.translation, drag.moved());
        self.motion = Motion {
            from: drag.translation,
            to_index: target,
            started: Instant::now(),
        };
        Some(target)
    }

    /// Adds a wheel event that moved `delta` along the axis, `started` when the trackpad
    /// reports a new gesture, and returns the side to step to.
    pub(super) fn wheel(&mut self, delta: Pixels, started: bool) -> Option<Side> {
        let (wheel, step) = Wheel::after(self.wheel, delta, started, Instant::now());
        self.wheel = Some(wheel);
        step
    }
}

impl Scroll {
    /// Reads the state of the carousel `id`, follows `index` and asks for the next frame
    /// while the track moves. `snaps` computes the snap points from the viewport length.
    pub(super) fn sync(
        id: &ElementId,
        index: usize,
        items: usize,
        snaps: impl FnOnce(Pixels) -> Vec<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let state = window.use_keyed_state(id.clone(), cx, |_, cx| CarouselState::new(index, cx));
        let viewport = state.read(cx).viewport.clone();
        let Some(length) = viewport.get() else {
            return Self::unmeasured(state, viewport, index, items, cx);
        };
        let snaps = snaps(length);
        let index = clamp_index(index, snaps.len());
        state.update(cx, |state, _| state.follow(index, length, &snaps));
        let current = state.read(cx);
        if current.motion.running() {
            window.request_animation_frame();
        }
        Self {
            focus: current.focus.clone(),
            translation: current.shown(&snaps),
            count: snaps.len(),
            state,
            viewport,
            snaps,
            index,
        }
    }

    /// The first frame, before the viewport is measured: one snap per item, no translation.
    fn unmeasured(
        state: Entity<CarouselState>,
        viewport: Rc<Cell<Option<Pixels>>>,
        index: usize,
        items: usize,
        cx: &App,
    ) -> Self {
        Self {
            focus: state.read(cx).focus.clone(),
            state,
            viewport,
            snaps: Vec::new(),
            count: items,
            index: clamp_index(index, items),
            translation: px(0.),
        }
    }
}

/// Stores the measured viewport length when it moved by a pixel or more, and asks for a frame
/// that uses it. Smaller differences come from pixel snapping.
pub(super) fn measure(viewport: &Cell<Option<Pixels>>, length: Pixels, window: &mut Window) {
    if viewport
        .get()
        .is_none_or(|stored| (stored - length).abs() >= px(1.))
    {
        viewport.set(Some(length));
        window.request_animation_frame();
    }
}

fn snap_at(snaps: &[Pixels], index: usize) -> Pixels {
    snaps.get(index).copied().unwrap_or(px(0.))
}

/// The translation `elapsed` after a motion from `from` to `to` started, with an ease-out
/// curve over [`DURATION`].
fn translation(from: Pixels, to: Pixels, elapsed: Duration) -> Pixels {
    let progress = (elapsed.as_secs_f32() / DURATION.as_secs_f32()).min(1.);
    from + (to - from) * ease_out(progress)
}

/// CSS `ease-out`: fast at the start, slow at the end.
fn ease_out(progress: f32) -> f32 {
    1. - (1. - progress).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_eases_to_the_target() {
        let ms = Duration::from_millis;
        assert_eq!(translation(px(0.), px(100.), ms(0)), px(0.));
        assert_eq!(translation(px(0.), px(100.), ms(150)), px(75.));
        assert_eq!(translation(px(0.), px(100.), ms(300)), px(100.));
        assert_eq!(translation(px(0.), px(100.), ms(1000)), px(100.));
        assert_eq!(translation(px(100.), px(0.), ms(150)), px(25.));
    }

    #[test]
    fn wheel_steps_once_per_gesture() {
        let start = Instant::now();
        let ms = |ms| start + Duration::from_millis(ms);
        let (wheel, step) = Wheel::after(None, px(-12.), true, ms(0));
        assert_eq!(step, None);
        let (wheel, step) = Wheel::after(Some(wheel), px(-12.), false, ms(16));
        assert_eq!(step, Some(Side::Next));
        let (wheel, step) = Wheel::after(Some(wheel), px(-40.), false, ms(32));
        assert_eq!(step, None);
        let (_, step) = Wheel::after(Some(wheel), px(30.), true, ms(48));
        assert_eq!(step, Some(Side::Previous));
    }

    #[test]
    fn wheel_pause_starts_a_new_gesture() {
        let start = Instant::now();
        let (wheel, step) = Wheel::after(None, px(25.), false, start);
        assert_eq!(step, Some(Side::Previous));
        let (_, step) = Wheel::after(Some(wheel), px(25.), false, start + WHEEL_PAUSE);
        assert_eq!(step, Some(Side::Previous));
    }
}
