//! The fold animation of an [`AccordionItem`](super::AccordionItem)'s content.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Div, ElementId, Entity, Pixels, SharedString, Task, Window, div, prelude::*,
    px,
};

/// How long an item takes to unfold or fold, like shadcn's `animate-accordion-down`.
const DURATION: Duration = Duration::from_millis(200);

/// Visibility of an item's content: it unfolds and folds over [`DURATION`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Closed,
    Opening,
    Open,
    Closing,
}

/// The phase after a render with `open`. Only the timer of a transition settles
/// `Opening` into `Open` and `Closing` into `Closed`.
fn next_phase(phase: Phase, open: bool) -> Phase {
    match (open, phase) {
        (true, Phase::Open) => Phase::Open,
        (true, _) => Phase::Opening,
        (false, Phase::Closed) => Phase::Closed,
        (false, _) => Phase::Closing,
    }
}

/// The share of its full height that an item's content shows: it moves from `from` to `to`
/// over [`DURATION`] with an ease-out curve.
#[derive(Clone, Copy, Debug)]
struct Motion {
    from: f32,
    to: f32,
    started: Instant,
}

impl Motion {
    fn at_rest(open: bool) -> Self {
        let fraction = if open { 1. } else { 0. };
        Self {
            from: fraction,
            to: fraction,
            started: Instant::now(),
        }
    }

    fn fraction(&self) -> f32 {
        fraction(self.from, self.to, self.started.elapsed())
    }
}

/// The share shown `elapsed` after a motion from `from` to `to` started.
fn fraction(from: f32, to: f32, elapsed: Duration) -> f32 {
    let progress = (elapsed.as_secs_f32() / DURATION.as_secs_f32()).min(1.);
    from + (to - from) * ease_out(progress)
}

/// CSS `ease-out`: fast at the start, slow at the end.
fn ease_out(progress: f32) -> f32 {
    1. - (1. - progress).powi(2)
}

/// State of one item, kept while the accordion is in the element tree.
struct ItemState {
    phase: Phase,
    motion: Motion,
    height: Rc<Cell<Option<Pixels>>>,
    transition: Option<Task<()>>,
}

/// The content area of one item in its current phase.
pub(super) struct Panel {
    phase: Phase,
    fraction: f32,
    height: Rc<Cell<Option<Pixels>>>,
}

impl Panel {
    /// Reads the item state, moves it to the phase that follows `open` and asks for the next
    /// frame while the content moves.
    pub(super) fn sync(
        accordion: &ElementId,
        value: &SharedString,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let key = ElementId::NamedChild(Box::new(accordion.clone()), value.clone());
        let state = window.use_keyed_state(key, cx, |_, _| ItemState {
            phase: if open { Phase::Open } else { Phase::Closed },
            motion: Motion::at_rest(open),
            height: Rc::default(),
            transition: None,
        });
        let current = state.read(cx).phase;
        let phase = next_phase(current, open);
        if phase != current {
            enter(&state, phase, window, cx);
        }
        if matches!(phase, Phase::Opening | Phase::Closing) {
            window.request_animation_frame();
        }
        let state = state.read(cx);
        Self {
            phase,
            fraction: match phase {
                Phase::Open => 1.,
                Phase::Closed => 0.,
                Phase::Opening | Phase::Closing => state.motion.fraction(),
            },
            height: state.height.clone(),
        }
    }

    /// The content in a wrapper of explicit height: its share of the full height while it
    /// unfolds or folds, and the full height once open. A height that does not depend on the
    /// text lets the parents of the accordion measure it right. When the measured height
    /// changes, the next frame uses it.
    pub(super) fn render(self, content: Div) -> Option<AnyElement> {
        if self.phase == Phase::Closed {
            return None;
        }
        let height = match self.height.get() {
            Some(full) => Some(full * self.fraction),
            None if self.phase == Phase::Open => None,
            None => Some(px(0.)),
        };
        let measured = self.height;
        Some(
            div()
                .flex()
                .flex_col()
                .overflow_hidden()
                .when_some(height, |wrapper, height| wrapper.h(height))
                .on_children_prepainted(move |bounds, window, _| {
                    let Some(bounds) = bounds.first() else {
                        return;
                    };
                    if height_changed(measured.get(), bounds.size.height) {
                        measured.set(Some(bounds.size.height));
                        window.request_animation_frame();
                    }
                })
                .child(content.flex_none())
                .into_any_element(),
        )
    }
}

/// Whether the content height moved by a pixel or more. Smaller differences come from pixel
/// snapping, and following them would redraw forever.
fn height_changed(stored: Option<Pixels>, measured: Pixels) -> bool {
    stored.is_none_or(|stored| (stored - measured).abs() >= px(1.))
}

/// Stores `phase`. A transition starts its motion from the share shown now, so a click during
/// a motion reverses it smoothly, and a timer settles it after [`DURATION`].
fn enter(state: &Entity<ItemState>, phase: Phase, window: &mut Window, cx: &mut App) {
    let (to, settled) = match phase {
        Phase::Opening => (1., Phase::Open),
        Phase::Closing => (0., Phase::Closed),
        Phase::Open | Phase::Closed => return,
    };
    let transition = {
        let state = state.clone();
        window.spawn(cx, async move |cx| {
            cx.background_executor().timer(DURATION).await;
            state
                .update(cx, |state, cx| {
                    state.phase = settled;
                    cx.notify();
                })
                .ok();
        })
    };
    state.update(cx, |state, _| {
        state.motion = Motion {
            from: state.motion.fraction(),
            to,
            started: Instant::now(),
        };
        state.phase = phase;
        state.transition = Some(transition);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_follows_open() {
        let cases = [
            (Phase::Closed, true, Phase::Opening),
            (Phase::Opening, true, Phase::Opening),
            (Phase::Open, true, Phase::Open),
            (Phase::Closing, true, Phase::Opening),
            (Phase::Closed, false, Phase::Closed),
            (Phase::Opening, false, Phase::Closing),
            (Phase::Open, false, Phase::Closing),
            (Phase::Closing, false, Phase::Closing),
        ];
        for (phase, open, next) in cases {
            assert_eq!(next_phase(phase, open), next, "{phase:?} {open}");
        }
    }

    #[test]
    fn shown_fraction_eases_from_start_to_end() {
        let ms = Duration::from_millis;
        assert_eq!(fraction(0., 1., ms(0)), 0.);
        assert_eq!(fraction(0., 1., ms(100)), 0.75);
        assert_eq!(fraction(0., 1., ms(200)), 1.);
        assert_eq!(fraction(0., 1., ms(500)), 1.);
        assert_eq!(fraction(1., 0., ms(100)), 0.25);
        assert_eq!(fraction(0.4, 0., ms(0)), 0.4);
        assert_eq!(fraction(0.4, 0., ms(200)), 0.);
    }

    #[test]
    fn snapping_does_not_change_the_height() {
        assert!(height_changed(None, px(55.5)));
        assert!(!height_changed(Some(px(55.5)), px(56.)));
        assert!(height_changed(Some(px(55.5)), px(78.)));
    }
}
