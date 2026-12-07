//! shadcn `<HoverCard>`: a card that opens when the pointer rests on its trigger.

use std::{cell::Cell, panic::Location, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Canvas, Div, ElementId, Entity, Pixels, Point, Size,
    Stateful, StyleRefinement, Window, anchored, black, canvas, div, point, prelude::*, px,
};

use crate::flip::MARGIN;
use crate::overlay::top_layer;
use crate::theme::{ActiveTheme, Theme};

mod lifecycle;
mod placement;

use lifecycle::{Delays, HoverState, Part, fade, set_hovered};
pub(crate) use lifecycle::{bounds_changed, size_changed};
use placement::{Placement, origin};

/// Side of the trigger the card opens on.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverCardSide {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// Alignment of the card along the side of the trigger.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverCardAlign {
    Start,
    #[default]
    Center,
    End,
}

/// A card that opens next to its trigger when the pointer rests on it, and closes when the
/// pointer leaves the trigger and the card. It keeps its hover state itself, keyed by its id;
/// set [`HoverCard::id`] when creating cards in a loop. The children are the content of the
/// card, and the style attributes style the card.
#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    trigger: Option<AnyElement>,
    delay: Duration,
    close_delay: Duration,
    side: HoverCardSide,
    align: HoverCardAlign,
    side_offset: Pixels,
    align_offset: Pixels,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(HoverCard);
impl_parent_element!(HoverCard);

impl Default for HoverCard {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl HoverCard {
    /// Creates a card without trigger, identified by its call site, with the Base UI delays
    /// and the shadcn placement: 4px below the trigger, centered on it.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            trigger: None,
            delay: Duration::from_millis(600),
            close_delay: Duration::from_millis(300),
            side: HoverCardSide::default(),
            align: HoverCardAlign::default(),
            side_offset: px(4.),
            align_offset: px(4.),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the hover state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the element that opens the card when the pointer rests on it.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets how long the pointer rests on the trigger before the card opens.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets how long the pointer stays away from the trigger and the card before it closes.
    pub fn close_delay(mut self, close_delay: Duration) -> Self {
        self.close_delay = close_delay;
        self
    }

    /// Sets the side of the trigger the card opens on.
    pub fn side(mut self, side: HoverCardSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the alignment of the card along the side of the trigger.
    pub fn align(mut self, align: HoverCardAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the gap between the trigger and the card.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// Sets the inset of a card aligned to the start or the end of the trigger.
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }
}

impl RenderOnce for HoverCard {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| HoverState::new());
        let delays = Delays {
            open: self.delay,
            close: self.close_delay,
        };
        let trigger_bounds = state.read(cx).trigger_bounds.clone();
        let wrapper = trigger_wrapper(&self.id, &state, delays)
            .children(self.trigger.take())
            .child(trigger_probe(trigger_bounds));
        wrapper.children(self.popup(&state, delays, window, cx))
    }
}

impl HoverCard {
    /// The card above the page while it is shown: at its place next to the trigger once the
    /// trigger and the card are measured, and invisible until then.
    fn popup(
        self,
        state: &Entity<HoverState>,
        delays: Delays,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let hover = state.read(cx);
        let phase = hover.phase();
        if !phase.shows_card() {
            return None;
        }
        let (trigger, measured) = (hover.trigger_bounds.get(), hover.card_size.clone());
        let position = trigger
            .zip(measured.get())
            .map(|(trigger, card)| origin(self.placement(), trigger, card, window.viewport_size()));
        let id = self.id.clone();
        let card = self
            .card(state, delays, phase.interactive(), cx.theme())
            .child(card_probe(measured));
        let card = fade(&id, card, phase);
        let card = match position {
            Some(_) => card,
            None => {
                window.request_animation_frame();
                div().opacity(0.).child(card).into_any_element()
            }
        };
        Some(above_page(position.unwrap_or_default(), card))
    }

    fn placement(&self) -> Placement {
        Placement {
            side: self.side,
            align: self.align,
            side_offset: self.side_offset,
            align_offset: self.align_offset,
        }
    }

    fn card(
        self,
        state: &Entity<HoverState>,
        delays: Delays,
        interactive: bool,
        theme: &Theme,
    ) -> Stateful<Div> {
        let mut card = div()
            .id(ElementId::NamedChild(Box::new(self.id), "card".into()))
            .relative()
            .flex()
            .flex_col()
            .w(px(256.))
            .p_2p5()
            .rounded(theme.radius_lg)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .shadow(card_shadow(theme))
            .when(interactive, |card| hoverable_card(card, state, delays));
        card.style().refine(&self.style);
        card.children(self.children)
    }
}

/// The element around the trigger that tracks the pointer. It adds no size or style.
fn trigger_wrapper(id: &ElementId, state: &Entity<HoverState>, delays: Delays) -> Stateful<Div> {
    let state = state.clone();
    div()
        .id(id.clone())
        .relative()
        .on_hover(move |hovered, window, cx| {
            set_hovered(&state, Part::Trigger, *hovered, delays, window, cx)
        })
}

/// The card takes the pointer: hovering it keeps it open, and the page below gets no pointer.
fn hoverable_card(
    card: Stateful<Div>,
    state: &Entity<HoverState>,
    delays: Delays,
) -> Stateful<Div> {
    let state = state.clone();
    card.occlude().on_hover(move |hovered, window, cx| {
        set_hovered(&state, Part::Card, *hovered, delays, window, cx)
    })
}

/// An empty layer over the trigger that stores its window bounds and asks for a new frame
/// when they change.
fn trigger_probe(stored: Rc<Cell<Option<Bounds<Pixels>>>>) -> Canvas<()> {
    canvas(
        move |bounds, window, _| {
            if bounds_changed(stored.get(), bounds) {
                stored.set(Some(bounds));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// An empty layer over the card that stores its size and asks for a new frame when it changes.
fn card_probe(stored: Rc<Cell<Option<Size<Pixels>>>>) -> Canvas<()> {
    canvas(
        move |bounds, window, _| {
            if size_changed(stored.get(), bounds.size) {
                stored.set(Some(bounds.size));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Draws the card above the rest of the window at `position`, kept 5px inside the window
/// like Base UI's `collisionPadding`.
fn above_page(position: Point<Pixels>, card: AnyElement) -> AnyElement {
    top_layer(
        anchored()
            .position(position)
            .snap_to_window_with_margin(MARGIN)
            .child(card),
    )
    .with_priority(1)
    .into_any_element()
}

/// The `ring-1 ring-foreground/10` ring and the `shadow-md` shadow of the card.
fn card_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: theme.foreground.opacity(0.1),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(4.)),
            blur_radius: px(6.),
            spread_radius: px(-1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(2.)),
            blur_radius: px(4.),
            spread_radius: px(-2.),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let card = HoverCard::new()
            .id("profile")
            .trigger("Hover")
            .delay(Duration::from_millis(10))
            .close_delay(Duration::from_millis(100))
            .side(HoverCardSide::Left)
            .align(HoverCardAlign::Start)
            .side_offset(px(8.))
            .align_offset(px(0.))
            .child("Content");
        assert_eq!(card.id, ElementId::Name("profile".into()));
        assert!(card.trigger.is_some());
        assert_eq!(card.delay, Duration::from_millis(10));
        assert_eq!(card.close_delay, Duration::from_millis(100));
        assert_eq!(card.side, HoverCardSide::Left);
        assert_eq!(card.align, HoverCardAlign::Start);
        assert_eq!(card.side_offset, px(8.));
        assert_eq!(card.align_offset, px(0.));
        assert_eq!(card.children.len(), 1);
    }

    #[test]
    fn defaults_follow_base_ui() {
        let card = HoverCard::new();
        assert_eq!(card.delay, Duration::from_millis(600));
        assert_eq!(card.close_delay, Duration::from_millis(300));
        assert_eq!(card.side, HoverCardSide::Bottom);
        assert_eq!(card.align, HoverCardAlign::Center);
        assert_eq!(card.side_offset, px(4.));
        assert_eq!(card.align_offset, px(4.));
        assert!(card.trigger.is_none());
        assert!(card.children.is_empty());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = HoverCard::new();
        let second = HoverCard::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn card_shadow_is_ring_and_md_shadow() {
        let theme = Theme::light();
        let shadow = card_shadow(&theme);
        let values: Vec<_> = shadow
            .iter()
            .map(|shadow| {
                (
                    shadow.color,
                    shadow.offset,
                    shadow.blur_radius,
                    shadow.spread_radius,
                )
            })
            .collect();
        assert_eq!(
            values,
            vec![
                (
                    theme.foreground.opacity(0.1),
                    point(px(0.), px(0.)),
                    px(0.),
                    px(1.)
                ),
                (black().opacity(0.1), point(px(0.), px(4.)), px(6.), px(-1.)),
                (black().opacity(0.1), point(px(0.), px(2.)), px(4.), px(-2.)),
            ]
        );
    }
}
