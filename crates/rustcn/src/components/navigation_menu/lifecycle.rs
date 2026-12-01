//! The open state of a [`NavigationMenu`](super::NavigationMenu): which item is shown, the
//! hover delays, the click to pin, the dismissal, and the measured row, triggers and content.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use gpui::{App, Bounds, Canvas, Entity, Pixels, Size, Task, Window, canvas, prelude::*};

use crate::components::hover_card::{bounds_changed, size_changed};

/// How long the pointer rests on a trigger before its content opens (Base UI `delay`).
const OPEN_DELAY: Duration = Duration::from_millis(50);
/// How long the pointer stays away before the content closes (Base UI `closeDelay`).
const CLOSE_DELAY: Duration = Duration::from_millis(50);

/// Which item of the menu is open. A pinned item was opened by a click and stays open when
/// the pointer leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Closed,
    Opening(usize),
    Open { item: usize, pinned: bool },
    Closing(usize),
}

/// What moves the menu from one phase to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    Hover(usize),
    HoverContent,
    Leave,
    Click(usize),
    Elapsed,
    Dismiss,
}

/// The phase after `event`.
fn next_phase(phase: Phase, event: Event) -> Phase {
    match (phase, event) {
        (Phase::Closed, Event::Hover(item)) => Phase::Opening(item),
        (Phase::Opening(_), Event::Hover(item)) => Phase::Opening(item),
        (Phase::Opening(_), Event::Leave | Event::Dismiss) => Phase::Closed,
        (Phase::Opening(item), Event::Elapsed) => Phase::Open {
            item,
            pinned: false,
        },
        (Phase::Open { pinned, .. }, Event::Hover(item)) => Phase::Open { item, pinned },
        (
            Phase::Open {
                item,
                pinned: false,
            },
            Event::Leave,
        ) => Phase::Closing(item),
        (Phase::Open { item, pinned: true }, Event::Click(clicked)) if item == clicked => {
            Phase::Closed
        }
        (Phase::Open { .. }, Event::Dismiss) => Phase::Closed,
        (Phase::Closing(_), Event::Hover(item)) => Phase::Open {
            item,
            pinned: false,
        },
        (Phase::Closing(item), Event::HoverContent) => Phase::Open {
            item,
            pinned: false,
        },
        (Phase::Closing(_), Event::Elapsed | Event::Dismiss) => Phase::Closed,
        (_, Event::Click(item)) => Phase::Open { item, pinned: true },
        (phase, _) => phase,
    }
}

/// The timer a phase starts when it is entered.
fn timeout(phase: Phase) -> Option<Duration> {
    match phase {
        Phase::Opening(_) => Some(OPEN_DELAY),
        Phase::Closing(_) => Some(CLOSE_DELAY),
        Phase::Closed | Phase::Open { .. } => None,
    }
}

/// The item whose content is shown in `phase`.
pub(super) fn shown(phase: Phase) -> Option<usize> {
    match phase {
        Phase::Open { item, .. } | Phase::Closing(item) => Some(item),
        Phase::Closed | Phase::Opening(_) => None,
    }
}

/// State of one menu, kept while it is in the element tree.
pub(super) struct MenuState {
    phase: Phase,
    hovered_trigger: Option<usize>,
    content_hovered: bool,
    timer: Option<Task<()>>,
    pub(super) trigger_bounds: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
    pub(super) row_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub(super) content_size: Rc<Cell<Option<Size<Pixels>>>>,
}

impl MenuState {
    pub(super) fn new() -> Self {
        Self {
            phase: Phase::Closed,
            hovered_trigger: None,
            content_hovered: false,
            timer: None,
            trigger_bounds: Rc::default(),
            row_bounds: Rc::default(),
            content_size: Rc::default(),
        }
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    /// The hover event of the pointer over the triggers and the content.
    fn hover_event(&self) -> Event {
        match (self.hovered_trigger, self.content_hovered) {
            (Some(item), _) => Event::Hover(item),
            (None, true) => Event::HoverContent,
            (None, false) => Event::Leave,
        }
    }
}

/// Records that the pointer entered or left the trigger of `item`.
pub(super) fn hover_trigger(
    state: &Entity<MenuState>,
    item: usize,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    update_hover(state, window, cx, |state| match hovered {
        true => state.hovered_trigger = Some(item),
        false if state.hovered_trigger == Some(item) => state.hovered_trigger = None,
        false => {}
    });
}

/// Records that the pointer entered or left the content.
pub(super) fn hover_content(
    state: &Entity<MenuState>,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    update_hover(state, window, cx, |state| state.content_hovered = hovered);
}

/// Feeds a click on the trigger of `item`.
pub(super) fn click(state: &Entity<MenuState>, item: usize, window: &mut Window, cx: &mut App) {
    feed(state, Event::Click(item), window, cx);
}

/// Feeds a mouse down outside the content and the row.
pub(super) fn dismiss(state: &Entity<MenuState>, window: &mut Window, cx: &mut App) {
    feed(state, Event::Dismiss, window, cx);
}

/// Applies `change` to the hover flags, and feeds the hover event when they changed.
fn update_hover(
    state: &Entity<MenuState>,
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut MenuState),
) {
    let event = state.update(cx, |state, _| {
        let before = (state.hovered_trigger, state.content_hovered);
        change(state);
        let after = (state.hovered_trigger, state.content_hovered);
        (before != after).then(|| state.hover_event())
    });
    if let Some(event) = event {
        feed(state, event, window, cx);
    }
}

fn feed(state: &Entity<MenuState>, event: Event, window: &mut Window, cx: &mut App) {
    let current = state.read(cx).phase;
    let next = next_phase(current, event);
    if next != current {
        enter(state, next, window, cx);
    }
}

/// Stores `phase` and replaces the timer of the previous phase with its own, which cancels the
/// previous one.
fn enter(state: &Entity<MenuState>, phase: Phase, window: &mut Window, cx: &mut App) {
    let timer = timeout(phase).map(|duration| start_timer(state, duration, window, cx));
    state.update(cx, |state, cx| {
        state.phase = phase;
        state.timer = timer;
        if phase == Phase::Closed {
            state.content_hovered = false;
        }
        cx.notify();
    });
}

fn start_timer(
    state: &Entity<MenuState>,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let state = state.clone();
    window.spawn(cx, async move |cx| {
        cx.background_executor().timer(duration).await;
        cx.update(|window, cx| feed(&state, Event::Elapsed, window, cx))
            .ok();
    })
}

/// An empty layer over the row that stores its window bounds.
pub(super) fn row_probe(state: &Entity<MenuState>, cx: &App) -> Canvas<()> {
    let stored = state.read(cx).row_bounds.clone();
    probe(move |bounds, window| {
        if bounds_changed(stored.get(), bounds) {
            stored.set(Some(bounds));
            window.request_animation_frame();
        }
    })
}

/// An empty layer over the trigger of `item` that stores its window bounds.
pub(super) fn trigger_probe(state: &Entity<MenuState>, item: usize, cx: &App) -> Canvas<()> {
    let stored = state.read(cx).trigger_bounds.clone();
    probe(move |bounds, window| {
        let previous = stored.borrow().get(&item).copied();
        if bounds_changed(previous, bounds) {
            stored.borrow_mut().insert(item, bounds);
            window.request_animation_frame();
        }
    })
}

/// An empty layer over the content that stores its size.
pub(super) fn content_probe(state: &Entity<MenuState>, cx: &App) -> Canvas<()> {
    let stored = state.read(cx).content_size.clone();
    probe(move |bounds, window| {
        if size_changed(stored.get(), bounds.size) {
            stored.set(Some(bounds.size));
            window.request_animation_frame();
        }
    })
}

/// An empty layer over its parent that passes its window bounds to `store` before painting.
fn probe(store: impl Fn(Bounds<Pixels>, &mut Window) + 'static) -> Canvas<()> {
    canvas(
        move |bounds, window, _| store(bounds, window),
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(item: usize, pinned: bool) -> Phase {
        Phase::Open { item, pinned }
    }

    #[test]
    fn phase_follows_pointer_clicks_and_timers() {
        let cases = [
            (Phase::Closed, Event::Hover(1), Phase::Opening(1)),
            (Phase::Closed, Event::Click(1), open(1, true)),
            (Phase::Closed, Event::HoverContent, Phase::Closed),
            (Phase::Closed, Event::Leave, Phase::Closed),
            (Phase::Closed, Event::Elapsed, Phase::Closed),
            (Phase::Closed, Event::Dismiss, Phase::Closed),
            (Phase::Opening(0), Event::Hover(1), Phase::Opening(1)),
            (Phase::Opening(0), Event::Hover(0), Phase::Opening(0)),
            (Phase::Opening(0), Event::Leave, Phase::Closed),
            (Phase::Opening(0), Event::Dismiss, Phase::Closed),
            (Phase::Opening(0), Event::Elapsed, open(0, false)),
            (Phase::Opening(0), Event::Click(1), open(1, true)),
            (Phase::Opening(0), Event::HoverContent, Phase::Opening(0)),
            (open(0, false), Event::Hover(1), open(1, false)),
            (open(0, true), Event::Hover(1), open(1, true)),
            (open(0, false), Event::Leave, Phase::Closing(0)),
            (open(0, true), Event::Leave, open(0, true)),
            (open(0, false), Event::Click(0), open(0, true)),
            (open(0, true), Event::Click(0), Phase::Closed),
            (open(0, false), Event::Click(1), open(1, true)),
            (open(0, true), Event::Click(1), open(1, true)),
            (open(0, false), Event::Dismiss, Phase::Closed),
            (open(0, true), Event::Dismiss, Phase::Closed),
            (open(0, false), Event::HoverContent, open(0, false)),
            (open(0, false), Event::Elapsed, open(0, false)),
            (Phase::Closing(0), Event::Hover(1), open(1, false)),
            (Phase::Closing(0), Event::HoverContent, open(0, false)),
            (Phase::Closing(0), Event::Click(1), open(1, true)),
            (Phase::Closing(0), Event::Elapsed, Phase::Closed),
            (Phase::Closing(0), Event::Dismiss, Phase::Closed),
            (Phase::Closing(0), Event::Leave, Phase::Closing(0)),
        ];
        for (phase, event, next) in cases {
            assert_eq!(next_phase(phase, event), next, "{phase:?} {event:?}");
        }
    }

    #[test]
    fn each_phase_starts_its_timer() {
        assert_eq!(timeout(Phase::Opening(0)), Some(Duration::from_millis(50)));
        assert_eq!(timeout(Phase::Closing(0)), Some(Duration::from_millis(50)));
        assert_eq!(timeout(open(0, false)), None);
        assert_eq!(timeout(Phase::Closed), None);
    }

    #[test]
    fn shown_item_is_open_or_closing() {
        assert_eq!(shown(Phase::Closed), None);
        assert_eq!(shown(Phase::Opening(1)), None);
        assert_eq!(shown(open(1, false)), Some(1));
        assert_eq!(shown(open(2, true)), Some(2));
        assert_eq!(shown(Phase::Closing(3)), Some(3));
    }
}
