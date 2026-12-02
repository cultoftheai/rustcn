//! The slide of a [`Drawer`](super::Drawer)'s panel in from its edge and back out.

use std::time::{Duration, Instant};

use gpui::{App, ElementId, Entity, Pixels, Task, Window, px};

use crate::components::alert_dialog::lifecycle::Phase;

/// How far the panel slides past its own extent (`calc(100% + 2px)`).
const GAP: Pixels = px(2.);

/// How long the panel slides: the fade of the dialog lifecycle, which removes a closing drawer
/// after 100ms.
const SLIDE: Duration = Duration::from_millis(100);

/// The motion of one panel, kept while the drawer is in the element tree.
struct SlideState {
    phase: Phase,
    started: Instant,
    settled: bool,
    settle: Option<Task<()>>,
}

/// The offset of the panel from its edge: its extent plus 2px at `progress` 0, 0px at
/// `progress` 1.
pub(super) fn offset(progress: f32, extent: Pixels) -> Pixels {
    (extent + GAP) * (1. - progress)
}

/// How far the panel is in, from 0 to 1, `elapsed` after it entered `phase`.
fn progress(phase: Phase, elapsed: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / SLIDE.as_secs_f32()).min(1.);
    match phase {
        Phase::Open => t,
        Phase::Closing => 1. - t,
        Phase::Closed => 0.,
    }
}

/// The progress of this frame. A new phase starts a motion, which asks for frames until its
/// timer settles it.
pub(super) fn sync(id: &ElementId, phase: Phase, window: &mut Window, cx: &mut App) -> f32 {
    let key = ElementId::NamedChild(Box::new(id.clone()), "slide".into());
    let state = window.use_keyed_state(key, cx, |_, _| SlideState {
        phase: Phase::Closed,
        started: Instant::now(),
        settled: true,
        settle: None,
    });
    if state.read(cx).phase != phase {
        start(&state, phase, window, cx);
    }
    let state = state.read(cx);
    if state.settled {
        return settled_progress(phase);
    }
    window.request_animation_frame();
    progress(phase, state.started.elapsed())
}

/// The progress once the motion of `phase` has ended.
fn settled_progress(phase: Phase) -> f32 {
    match phase {
        Phase::Open => 1.,
        Phase::Closing | Phase::Closed => 0.,
    }
}

fn start(state: &Entity<SlideState>, phase: Phase, window: &mut Window, cx: &mut App) {
    let settle = window.spawn(cx, {
        let state = state.clone();
        async move |cx| {
            cx.background_executor().timer(SLIDE).await;
            state
                .update(cx, |state, cx| {
                    state.settled = true;
                    cx.notify();
                })
                .ok();
        }
    });
    state.update(cx, |state, _| {
        state.phase = phase;
        state.started = Instant::now();
        state.settled = false;
        state.settle = Some(settle);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_moves_the_panel_by_its_extent() {
        assert_eq!(offset(0., px(100.)), px(102.));
        assert_eq!(offset(0.5, px(100.)), px(51.));
        assert_eq!(offset(1., px(100.)), px(0.));
    }

    #[test]
    fn progress_follows_phase_and_time() {
        let ms = Duration::from_millis;
        assert_eq!(progress(Phase::Open, ms(0)), 0.);
        assert_eq!(progress(Phase::Open, ms(50)), 0.5);
        assert_eq!(progress(Phase::Open, ms(200)), 1.);
        assert_eq!(progress(Phase::Closing, ms(0)), 1.);
        assert_eq!(progress(Phase::Closing, ms(50)), 0.5);
        assert_eq!(progress(Phase::Closing, ms(200)), 0.);
        assert_eq!(progress(Phase::Closed, ms(50)), 0.);
    }
}
