//! The open and close lifecycle of a [`Tooltip`](super::Tooltip): the open delay, the
//! fade in and out, the dismissal by a press, and the measured trigger and popup.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ElementId, Entity, Pixels, Size, Task,
    Window, prelude::*,
};

/// How long the tooltip fades in and out: the 150ms default duration of tw-animate-css.
const FADE: Duration = Duration::from_millis(150);

/// Visibility of a tooltip: it opens after the delay, fades out when the pointer leaves the
/// trigger, and hides at once when the trigger is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Closed,
    Opening,
    Open,
    FadingOut,
    Dismissed,
}

impl Phase {
    /// Whether the popup is rendered.
    pub(super) fn shows_popup(self) -> bool {
        matches!(self, Phase::Open | Phase::FadingOut)
    }
}

/// What moves a tooltip from one phase to the next: the pointer enters or leaves the trigger,
/// presses it, or the timer of the phase ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Event {
    Enter,
    Leave,
    Press,
    Elapsed,
}

/// The phase after `event`.
fn next_phase(phase: Phase, event: Event) -> Phase {
    match (phase, event) {
        (Phase::Closed, Event::Enter) => Phase::Opening,
        (Phase::Closed, _) => Phase::Closed,
        (Phase::Opening, Event::Enter) => Phase::Opening,
        (Phase::Opening, Event::Leave) => Phase::Closed,
        (Phase::Opening, Event::Press) => Phase::Dismissed,
        (Phase::Opening, Event::Elapsed) => Phase::Open,
        (Phase::Open, Event::Leave) => Phase::FadingOut,
        (Phase::Open, Event::Press) => Phase::Dismissed,
        (Phase::Open, _) => Phase::Open,
        (Phase::FadingOut, Event::Enter) => Phase::Open,
        (Phase::FadingOut, Event::Elapsed) => Phase::Closed,
        (Phase::FadingOut, _) => Phase::FadingOut,
        (Phase::Dismissed, Event::Leave) => Phase::Closed,
        (Phase::Dismissed, _) => Phase::Dismissed,
    }
}

/// The timer a phase starts when it is entered.
fn timeout(phase: Phase, delay: Duration) -> Option<Duration> {
    match phase {
        Phase::Opening => Some(delay),
        Phase::FadingOut => Some(FADE),
        Phase::Open | Phase::Closed | Phase::Dismissed => None,
    }
}

/// State of one tooltip, kept while it is in the element tree.
pub(super) struct TooltipState {
    phase: Phase,
    timer: Option<Task<()>>,
    pub(super) trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) popup_size: Rc<Cell<Option<Size<Pixels>>>>,
}

impl TooltipState {
    pub(super) fn new() -> Self {
        Self {
            phase: Phase::Closed,
            timer: None,
            trigger_bounds: Rc::default(),
            popup_size: Rc::default(),
        }
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }
}

/// Moves the tooltip to the phase after `event`, if it changes.
pub(super) fn feed(
    state: &Entity<TooltipState>,
    event: Event,
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let current = state.read(cx).phase;
    let next = next_phase(current, event);
    if next != current {
        enter(state, next, delay, window, cx);
    }
}

/// Stores `phase` and replaces the timer of the previous phase with its own, which cancels the
/// previous one.
fn enter(
    state: &Entity<TooltipState>,
    phase: Phase,
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) {
    let timer =
        timeout(phase, delay).map(|duration| start_timer(state, duration, delay, window, cx));
    state.update(cx, |state, cx| {
        state.phase = phase;
        state.timer = timer;
        if !phase.shows_popup() {
            state.popup_size.set(None);
        }
        cx.notify();
    });
}

fn start_timer(
    state: &Entity<TooltipState>,
    duration: Duration,
    delay: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let state = state.clone();
    window.spawn(cx, async move |cx| {
        cx.background_executor().timer(duration).await;
        cx.update(|window, cx| feed(&state, Event::Elapsed, delay, window, cx))
            .ok();
    })
}

/// The popup with its fade: in while it is open, out while it fades out.
pub(super) fn fade<E: IntoElement + Styled + 'static>(
    id: &ElementId,
    popup: E,
    phase: Phase,
) -> AnyElement {
    match phase {
        Phase::FadingOut => popup
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-out".into()),
                Animation::new(FADE),
                |popup, delta| popup.opacity(1. - delta),
            )
            .into_any_element(),
        _ => popup
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-in".into()),
                Animation::new(FADE),
                |popup, delta| popup.opacity(delta),
            )
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_follows_pointer_presses_and_timers() {
        let cases = [
            (Phase::Closed, Event::Enter, Phase::Opening),
            (Phase::Closed, Event::Leave, Phase::Closed),
            (Phase::Closed, Event::Press, Phase::Closed),
            (Phase::Closed, Event::Elapsed, Phase::Closed),
            (Phase::Opening, Event::Enter, Phase::Opening),
            (Phase::Opening, Event::Leave, Phase::Closed),
            (Phase::Opening, Event::Press, Phase::Dismissed),
            (Phase::Opening, Event::Elapsed, Phase::Open),
            (Phase::Open, Event::Enter, Phase::Open),
            (Phase::Open, Event::Leave, Phase::FadingOut),
            (Phase::Open, Event::Press, Phase::Dismissed),
            (Phase::Open, Event::Elapsed, Phase::Open),
            (Phase::FadingOut, Event::Enter, Phase::Open),
            (Phase::FadingOut, Event::Leave, Phase::FadingOut),
            (Phase::FadingOut, Event::Press, Phase::FadingOut),
            (Phase::FadingOut, Event::Elapsed, Phase::Closed),
            (Phase::Dismissed, Event::Enter, Phase::Dismissed),
            (Phase::Dismissed, Event::Leave, Phase::Closed),
            (Phase::Dismissed, Event::Press, Phase::Dismissed),
            (Phase::Dismissed, Event::Elapsed, Phase::Dismissed),
        ];
        for (phase, event, next) in cases {
            assert_eq!(next_phase(phase, event), next, "{phase:?} {event:?}");
        }
    }

    #[test]
    fn each_phase_starts_its_timer() {
        let delay = Duration::from_millis(500);
        assert_eq!(timeout(Phase::Opening, delay), Some(delay));
        assert_eq!(timeout(Phase::FadingOut, delay), Some(FADE));
        assert_eq!(timeout(Phase::Open, delay), None);
        assert_eq!(timeout(Phase::Closed, delay), None);
        assert_eq!(timeout(Phase::Dismissed, delay), None);
    }
}
