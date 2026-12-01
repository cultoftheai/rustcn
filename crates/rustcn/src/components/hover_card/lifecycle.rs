//! The hover lifecycle of a [`HoverCard`](super::HoverCard): the open and close delays, the
//! fade in and out, and the measured trigger and card.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ElementId, Entity, Pixels, Size, Task,
    Window, prelude::*, px,
};

/// How long the card fades in and out.
const FADE: Duration = Duration::from_millis(100);

/// Visibility of a card: it opens after the open delay, and closes after the close delay and
/// a 100ms fade-out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Closed,
    Opening,
    Open,
    Closing,
    FadingOut,
}

impl Phase {
    /// Whether the card is rendered.
    pub(super) fn shows_card(self) -> bool {
        matches!(self, Phase::Open | Phase::Closing | Phase::FadingOut)
    }

    /// Whether the card takes the pointer.
    pub(super) fn interactive(self) -> bool {
        matches!(self, Phase::Open | Phase::Closing)
    }
}

/// What moves a card from one phase to the next: the pointer enters or leaves the trigger and
/// the card, or the timer of the phase ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Enter,
    Leave,
    Elapsed,
}

/// The phase after `event`.
fn next_phase(phase: Phase, event: Event) -> Phase {
    match (phase, event) {
        (Phase::Closed, Event::Enter) => Phase::Opening,
        (Phase::Closed, _) => Phase::Closed,
        (Phase::Opening, Event::Enter) => Phase::Opening,
        (Phase::Opening, Event::Leave) => Phase::Closed,
        (Phase::Opening, Event::Elapsed) => Phase::Open,
        (Phase::Open, Event::Leave) => Phase::Closing,
        (Phase::Open, _) => Phase::Open,
        (Phase::Closing, Event::Enter) => Phase::Open,
        (Phase::Closing, Event::Leave) => Phase::Closing,
        (Phase::Closing, Event::Elapsed) => Phase::FadingOut,
        (Phase::FadingOut, Event::Enter) => Phase::Open,
        (Phase::FadingOut, Event::Leave) => Phase::FadingOut,
        (Phase::FadingOut, Event::Elapsed) => Phase::Closed,
    }
}

/// How long the pointer rests on the trigger before the card opens, and how long it stays
/// away before the card closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Delays {
    pub(super) open: Duration,
    pub(super) close: Duration,
}

/// The timer a phase starts when it is entered.
fn timeout(phase: Phase, delays: Delays) -> Option<Duration> {
    match phase {
        Phase::Opening => Some(delays.open),
        Phase::Closing => Some(delays.close),
        Phase::FadingOut => Some(FADE),
        Phase::Open | Phase::Closed => None,
    }
}

/// The part of a card that the pointer enters or leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Trigger,
    Card,
}

/// State of one card, kept while it is in the element tree.
pub(super) struct HoverState {
    phase: Phase,
    trigger_hovered: bool,
    card_hovered: bool,
    timer: Option<Task<()>>,
    pub(super) trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) card_size: Rc<Cell<Option<Size<Pixels>>>>,
}

impl HoverState {
    pub(super) fn new() -> Self {
        Self {
            phase: Phase::Closed,
            trigger_hovered: false,
            card_hovered: false,
            timer: None,
            trigger_bounds: Rc::default(),
            card_size: Rc::default(),
        }
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    fn hovered(&self) -> bool {
        self.trigger_hovered || self.card_hovered
    }
}

/// Records that the pointer entered or left `part`. When the pointer enters or leaves the
/// trigger and the card as a whole, the card moves to its next phase.
pub(super) fn set_hovered(
    state: &Entity<HoverState>,
    part: Part,
    hovered: bool,
    delays: Delays,
    window: &mut Window,
    cx: &mut App,
) {
    let event = state.update(cx, |state, _| {
        let before = state.hovered();
        match part {
            Part::Trigger => state.trigger_hovered = hovered,
            Part::Card => state.card_hovered = hovered,
        }
        let after = state.hovered();
        (before != after).then_some(if after { Event::Enter } else { Event::Leave })
    });
    if let Some(event) = event {
        feed(state, event, delays, window, cx);
    }
}

fn feed(
    state: &Entity<HoverState>,
    event: Event,
    delays: Delays,
    window: &mut Window,
    cx: &mut App,
) {
    let current = state.read(cx).phase;
    let next = next_phase(current, event);
    if next != current {
        enter(state, next, delays, window, cx);
    }
}

/// Stores `phase` and replaces the timer of the previous phase with its own, which cancels the
/// previous one.
fn enter(
    state: &Entity<HoverState>,
    phase: Phase,
    delays: Delays,
    window: &mut Window,
    cx: &mut App,
) {
    let timer =
        timeout(phase, delays).map(|duration| start_timer(state, duration, delays, window, cx));
    state.update(cx, |state, cx| {
        state.phase = phase;
        state.timer = timer;
        if phase == Phase::Closed {
            state.card_hovered = false;
        }
        cx.notify();
    });
}

fn start_timer(
    state: &Entity<HoverState>,
    duration: Duration,
    delays: Delays,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let state = state.clone();
    window.spawn(cx, async move |cx| {
        cx.background_executor().timer(duration).await;
        cx.update(|window, cx| feed(&state, Event::Elapsed, delays, window, cx))
            .ok();
    })
}

/// The card with its fade: in while it is open or about to close, out while it fades out.
pub(super) fn fade<E: IntoElement + Styled + 'static>(
    id: &ElementId,
    card: E,
    phase: Phase,
) -> AnyElement {
    match phase {
        Phase::FadingOut => card
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-out".into()),
                Animation::new(FADE),
                |card, delta| card.opacity(1. - delta),
            )
            .into_any_element(),
        _ => card
            .with_animation(
                ElementId::NamedChild(Box::new(id.clone()), "fade-in".into()),
                Animation::new(FADE),
                |card, delta| card.opacity(delta),
            )
            .into_any_element(),
    }
}

/// Whether the measured trigger moved or changed size by a pixel or more. Smaller differences
/// come from pixel snapping, and following them would redraw forever.
pub(super) fn bounds_changed(stored: Option<Bounds<Pixels>>, measured: Bounds<Pixels>) -> bool {
    stored.is_none_or(|stored| {
        changed(stored.origin.x, measured.origin.x)
            || changed(stored.origin.y, measured.origin.y)
            || size_changed(Some(stored.size), measured.size)
    })
}

/// Whether the measured card changed size by a pixel or more.
pub(super) fn size_changed(stored: Option<Size<Pixels>>, measured: Size<Pixels>) -> bool {
    stored.is_none_or(|stored| {
        changed(stored.width, measured.width) || changed(stored.height, measured.height)
    })
}

fn changed(stored: Pixels, measured: Pixels) -> bool {
    (stored - measured).abs() >= px(1.)
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn phase_follows_pointer_and_timers() {
        let cases = [
            (Phase::Closed, Event::Enter, Phase::Opening),
            (Phase::Closed, Event::Leave, Phase::Closed),
            (Phase::Closed, Event::Elapsed, Phase::Closed),
            (Phase::Opening, Event::Enter, Phase::Opening),
            (Phase::Opening, Event::Leave, Phase::Closed),
            (Phase::Opening, Event::Elapsed, Phase::Open),
            (Phase::Open, Event::Enter, Phase::Open),
            (Phase::Open, Event::Leave, Phase::Closing),
            (Phase::Open, Event::Elapsed, Phase::Open),
            (Phase::Closing, Event::Enter, Phase::Open),
            (Phase::Closing, Event::Leave, Phase::Closing),
            (Phase::Closing, Event::Elapsed, Phase::FadingOut),
            (Phase::FadingOut, Event::Enter, Phase::Open),
            (Phase::FadingOut, Event::Leave, Phase::FadingOut),
            (Phase::FadingOut, Event::Elapsed, Phase::Closed),
        ];
        for (phase, event, next) in cases {
            assert_eq!(next_phase(phase, event), next, "{phase:?} {event:?}");
        }
    }

    #[test]
    fn each_phase_starts_its_timer() {
        let delays = Delays {
            open: Duration::from_millis(600),
            close: Duration::from_millis(300),
        };
        assert_eq!(timeout(Phase::Opening, delays), Some(delays.open));
        assert_eq!(timeout(Phase::Closing, delays), Some(delays.close));
        assert_eq!(timeout(Phase::FadingOut, delays), Some(FADE));
        assert_eq!(timeout(Phase::Open, delays), None);
        assert_eq!(timeout(Phase::Closed, delays), None);
    }

    #[test]
    fn snapping_does_not_move_the_card() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(80.), px(32.)));
        assert!(bounds_changed(None, bounds));
        assert!(!bounds_changed(
            Some(bounds),
            Bounds::new(point(px(10.5), px(20.5)), size(px(80.5), px(32.)))
        ));
        assert!(bounds_changed(
            Some(bounds),
            Bounds::new(point(px(10.), px(60.)), bounds.size)
        ));
        assert!(size_changed(None, size(px(256.), px(60.))));
        assert!(!size_changed(
            Some(size(px(256.), px(60.))),
            size(px(256.), px(60.5))
        ));
        assert!(size_changed(
            Some(size(px(256.), px(60.))),
            size(px(256.), px(80.))
        ));
    }
}
