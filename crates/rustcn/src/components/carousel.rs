//! shadcn `<Carousel>`.

use std::{cell::Cell, panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Div, DragMoveEvent, ElementId, Empty, Entity, EntityId, FocusHandle,
    MouseButton, Pixels, Point, ScrollWheelEvent, Stateful, StyleRefinement, TouchPhase, Window,
    div, prelude::*, px, relative,
};

use crate::{
    components::button::{Button, ButtonSize, ButtonVariant},
    icon::{Icon, IconName},
};

mod scroll;
mod snaps;

use scroll::{CarouselState, Scroll, measure};
use snaps::{can_scroll, snaps};

gpui::actions!(carousel, [Previous, Next]);

const KEY_CONTEXT: &str = "Carousel";

/// How far outside the carousel the previous and the next buttons sit (`-left-12`).
const BUTTON_OFFSET: Pixels = px(48.);

/// Binds the arrow keys that move a focused [`Carousel`] to the previous and the next slide.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("left", Previous, Some(KEY_CONTEXT)),
        gpui::KeyBinding::new("right", Next, Some(KEY_CONTEXT)),
    ]);
}

type ChangeHandler = dyn Fn(usize, &mut Window, &mut App);

/// The axis of a [`Carousel`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Where a snapped slide sits in the viewport of a [`Carousel`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselAlign {
    Start,
    #[default]
    Center,
}

/// A child of a [`Carousel`]: its content, its previous button or its next button.
pub enum CarouselChild {
    Content(CarouselContent),
    Previous(CarouselPrevious),
    Next(CarouselNext),
}

impl From<CarouselContent> for CarouselChild {
    fn from(content: CarouselContent) -> Self {
        Self::Content(content)
    }
}

impl From<CarouselPrevious> for CarouselChild {
    fn from(previous: CarouselPrevious) -> Self {
        Self::Previous(previous)
    }
}

impl From<CarouselNext> for CarouselChild {
    fn from(next: CarouselNext) -> Self {
        Self::Next(next)
    }
}

/// A row (or a column) of slides that moves from one snap to the next. The snap shown is the
/// `index` the caller passes; a button, an arrow key or a drag reports the new index to
/// [`Carousel::on_change`]. Its id defaults to the call site of [`Carousel::new`].
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    index: usize,
    orientation: CarouselOrientation,
    align: CarouselAlign,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
    content: Option<CarouselContent>,
    previous: Option<CarouselPrevious>,
    next: Option<CarouselNext>,
}

/// The slides of a [`Carousel`]: a viewport that clips the track of [`CarouselItem`]s.
pub struct CarouselContent {
    spacing: Pixels,
    style: StyleRefinement,
    items: Vec<CarouselItem>,
}

/// One slide of a [`CarouselContent`].
pub struct CarouselItem {
    basis: f32,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The round button before a [`Carousel`] that moves to the previous slide.
pub struct CarouselPrevious {
    variant: ButtonVariant,
    size: ButtonSize,
    style: StyleRefinement,
}

/// The round button after a [`Carousel`] that moves to the next slide.
pub struct CarouselNext {
    variant: ButtonVariant,
    size: ButtonSize,
    style: StyleRefinement,
}

/// The value of an active drag of a carousel: the state entity of the carousel.
#[derive(Clone, Copy)]
struct CarouselDrag {
    carousel: EntityId,
}

/// What the buttons, the keys and a drag need to move a carousel.
#[derive(Clone)]
struct Navigation {
    index: usize,
    count: usize,
    snaps: Rc<[Pixels]>,
    orientation: CarouselOrientation,
    state: Entity<CarouselState>,
    on_change: Option<Rc<ChangeHandler>>,
}

impl_styled!(
    Carousel,
    CarouselContent,
    CarouselItem,
    CarouselPrevious,
    CarouselNext
);
impl_parent_element!(CarouselItem);

impl Default for Carousel {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Carousel {
    /// Creates a horizontal, centered carousel on its first slide, without children,
    /// identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            index: 0,
            orientation: CarouselOrientation::default(),
            align: CarouselAlign::default(),
            on_change: None,
            style: StyleRefinement::default(),
            content: None,
            previous: None,
            next: None,
        }
    }

    /// Overrides the element id, which keys the internal state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the snap shown. An index past the last snap shows the last snap.
    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    /// Sets the axis of the carousel.
    pub fn orientation(mut self, orientation: CarouselOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets where a snapped slide sits in the viewport.
    pub fn align(mut self, align: CarouselAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the handler called with the new index when a button, an arrow key or a drag
    /// moves the carousel.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets the content, the previous button or the next button. A second child of the same
    /// kind replaces the first.
    pub fn child(mut self, child: impl Into<CarouselChild>) -> Self {
        match child.into() {
            CarouselChild::Content(content) => self.content = Some(content),
            CarouselChild::Previous(previous) => self.previous = Some(previous),
            CarouselChild::Next(next) => self.next = Some(next),
        }
        self
    }

    /// Sets several children, like [`Carousel::child`].
    pub fn children(self, children: impl IntoIterator<Item = impl Into<CarouselChild>>) -> Self {
        children.into_iter().fold(self, Self::child)
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = self.content.unwrap_or_default();
        let bases: Vec<f32> = content.items.iter().map(|item| item.basis).collect();
        let (spacing, align) = (content.spacing, self.align);
        let scroll = Scroll::sync(
            &self.id,
            self.index,
            bases.len(),
            |viewport| snaps(&bases, viewport, spacing, align),
            window,
            cx,
        );
        let navigation = Navigation {
            index: scroll.index,
            count: scroll.count,
            snaps: scroll.snaps.into(),
            orientation: self.orientation,
            state: scroll.state,
            on_change: self.on_change,
        };
        let (can_previous, can_next) = can_scroll(navigation.index, navigation.count);
        let mut root = root(&self.id, &navigation, &scroll.focus, scroll.viewport);
        root.style().refine(&self.style);
        let viewport = viewport(&self.id, &navigation)
            .child(content.render(self.orientation, scroll.translation));
        root.child(viewport)
            .children(
                self.previous
                    .map(|previous| previous.render(&self.id, &navigation, can_previous)),
            )
            .children(
                self.next
                    .map(|next| next.render(&self.id, &navigation, can_next)),
            )
    }
}

impl Default for CarouselContent {
    fn default() -> Self {
        Self {
            spacing: px(16.),
            style: StyleRefinement::default(),
            items: Vec::new(),
        }
    }
}

impl CarouselContent {
    /// Creates a content without items, with 16px between the items.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the padding before each item and the negative margin of the track.
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = spacing;
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: CarouselItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = CarouselItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The track, moved back by `translation` and pulled back by the spacing, with its items.
    fn render(self, orientation: CarouselOrientation, translation: Pixels) -> Div {
        let track = div().flex().relative();
        let mut track = match orientation {
            CarouselOrientation::Horizontal => track.ml(-self.spacing).left(-translation),
            CarouselOrientation::Vertical => track.flex_col().mt(-self.spacing).top(-translation),
        };
        track.style().refine(&self.style);
        let spacing = self.spacing;
        track.children(
            self.items
                .into_iter()
                .map(|item| item.render(orientation, spacing)),
        )
    }
}

impl Default for CarouselItem {
    fn default() -> Self {
        Self {
            basis: 1.,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl CarouselItem {
    /// Creates an item as long as the carousel.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the share of the carousel the item takes: `1.` is the whole carousel.
    pub fn basis(mut self, basis: f32) -> Self {
        self.basis = basis;
        self
    }

    fn render(self, orientation: CarouselOrientation, spacing: Pixels) -> Div {
        let item = div()
            .min_w_0()
            .flex_shrink_0()
            .flex_basis(relative(self.basis));
        let mut item = match orientation {
            CarouselOrientation::Horizontal => item.pl(spacing),
            CarouselOrientation::Vertical => item.pt(spacing),
        };
        item.style().refine(&self.style);
        item.children(self.children)
    }
}

impl Default for CarouselPrevious {
    fn default() -> Self {
        Self {
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconSmall,
            style: StyleRefinement::default(),
        }
    }
}

impl CarouselPrevious {
    /// Creates an outline, small icon button.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style of the button.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size of the button.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    fn render(self, id: &ElementId, navigation: &Navigation, enabled: bool) -> Div {
        let part = NavButton {
            side: Side::Previous,
            variant: self.variant,
            size: self.size,
            style: self.style,
        };
        part.render(id, navigation, enabled)
    }
}

impl Default for CarouselNext {
    fn default() -> Self {
        Self {
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconSmall,
            style: StyleRefinement::default(),
        }
    }
}

impl CarouselNext {
    /// Creates an outline, small icon button.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style of the button.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size of the button.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    fn render(self, id: &ElementId, navigation: &Navigation, enabled: bool) -> Div {
        let part = NavButton {
            side: Side::Next,
            variant: self.variant,
            size: self.size,
            style: self.style,
        };
        part.render(id, navigation, enabled)
    }
}

/// Which of the two buttons a part is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Previous,
    Next,
}

/// The previous or the next button with its settings.
struct NavButton {
    side: Side,
    variant: ButtonVariant,
    size: ButtonSize,
    style: StyleRefinement,
}

impl NavButton {
    /// The round button with its chevron, in a wrapper that places it outside the carousel.
    fn render(self, id: &ElementId, navigation: &Navigation, enabled: bool) -> Div {
        let (name, icon) = match (self.side, chevrons(navigation.orientation)) {
            (Side::Previous, (previous, _)) => ("previous", previous),
            (Side::Next, (_, next)) => ("next", next),
        };
        let (side, step) = (self.side, navigation.clone());
        let mut button = Button::new()
            .id(child_id(id, name))
            .variant(self.variant)
            .size(self.size)
            .rounded_full()
            .disabled(!enabled)
            .on_click(move |_, window, cx| step.step(side, window, cx))
            .child(Icon::new(icon));
        button.style().refine(&self.style);
        placement(navigation.orientation, self.side).child(button)
    }
}

impl Navigation {
    /// Reports the neighbor snap on `side`, unless the carousel is at that end.
    fn step(&self, side: Side, window: &mut Window, cx: &mut App) {
        let (can_previous, can_next) = can_scroll(self.index, self.count);
        match side {
            Side::Previous if can_previous => self.report(self.index - 1, window, cx),
            Side::Next if can_next => self.report(self.index + 1, window, cx),
            _ => {}
        }
    }

    fn report(&self, index: usize, window: &mut Window, cx: &mut App) {
        if let Some(handler) = &self.on_change {
            handler(index, window, cx);
        }
    }

    /// Steps once per horizontal wheel gesture over a horizontal carousel, and keeps that
    /// gesture from scrolling the page. Vertical wheels scroll the page.
    fn wheel(&self, event: &ScrollWheelEvent, window: &mut Window, cx: &mut App) {
        let delta = event.delta.pixel_delta(window.line_height());
        if self.orientation != CarouselOrientation::Horizontal || delta.x.abs() < delta.y.abs() {
            return;
        }
        cx.stop_propagation();
        let started = matches!(event.touch_phase, TouchPhase::Started);
        let side = self
            .state
            .update(cx, |state, _| state.wheel(delta.x, started));
        if let Some(side) = side {
            self.step(side, window, cx);
        }
    }

    /// The coordinate of `position` along the axis.
    fn along(&self, position: Point<Pixels>) -> Pixels {
        match self.orientation {
            CarouselOrientation::Horizontal => position.x,
            CarouselOrientation::Vertical => position.y,
        }
    }

    fn press(&self, position: Point<Pixels>, cx: &mut App) {
        let pointer = self.along(position);
        self.state
            .update(cx, |state, _| state.press(pointer, &self.snaps));
    }

    /// Moves the track with the pointer when the drag belongs to this carousel.
    fn drag(&self, event: &DragMoveEvent<CarouselDrag>, cx: &mut App) {
        if event.drag(cx).carousel != self.state.entity_id() {
            return;
        }
        let pointer = self.along(event.event.position);
        self.state.update(cx, |state, cx| {
            state.drag_to(pointer, &self.snaps);
            cx.notify();
        });
    }

    /// Ends a drag: the track eases to the snap the release picks, which is reported when it
    /// is a new one.
    fn release(&self, window: &mut Window, cx: &mut App) {
        let target = self.state.update(cx, |state, cx| {
            let target = state.release(self.index, &self.snaps);
            if target.is_some() {
                cx.notify();
            }
            target
        });
        if let Some(target) = target.filter(|target| *target != self.index) {
            self.report(target, window, cx);
        }
    }
}

/// The root: it measures its viewport, takes the focus on a press and handles the arrow keys.
fn root(
    id: &ElementId,
    navigation: &Navigation,
    focus: &FocusHandle,
    viewport: Rc<Cell<Option<Pixels>>>,
) -> Stateful<Div> {
    let orientation = navigation.orientation;
    let (previous, next, focused) = (navigation.clone(), navigation.clone(), focus.clone());
    div()
        .on_children_prepainted(move |bounds, window, _| {
            if let Some(bounds) = bounds.first() {
                measure(&viewport, length(bounds, orientation), window);
            }
        })
        .id(id.clone())
        .relative()
        .track_focus(focus)
        .key_context(KEY_CONTEXT)
        .on_action(move |_: &Previous, window, cx| previous.step(Side::Previous, window, cx))
        .on_action(move |_: &Next, window, cx| next.step(Side::Next, window, cx))
        .on_mouse_down(MouseButton::Left, move |_, window, _| {
            window.focus(&focused)
        })
}

/// The `overflow-hidden` box that clips the track and takes the drags and the wheel.
fn viewport(id: &ElementId, navigation: &Navigation) -> Stateful<Div> {
    let carousel = navigation.state.entity_id();
    let (press, dragged) = (navigation.clone(), navigation.clone());
    let (released, released_out) = (navigation.clone(), navigation.clone());
    let wheeled = navigation.clone();
    div()
        .id(child_id(id, "viewport"))
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            press.press(event.position, cx)
        })
        .on_drag(CarouselDrag { carousel }, |_, _, _, cx| cx.new(|_| Empty))
        .on_drag_move::<CarouselDrag>(move |event, _, cx| dragged.drag(event, cx))
        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
            released.release(window, cx)
        })
        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
            released_out.release(window, cx)
        })
        .on_scroll_wheel(move |event, window, cx| wheeled.wheel(event, window, cx))
}

/// The wrapper that places a button 48px outside the carousel, centered on the other axis.
fn placement(orientation: CarouselOrientation, side: Side) -> Div {
    let wrapper = div().absolute().flex();
    match (orientation, side) {
        (CarouselOrientation::Horizontal, Side::Previous) => wrapper
            .top_0()
            .bottom_0()
            .left(-BUTTON_OFFSET)
            .items_center(),
        (CarouselOrientation::Horizontal, Side::Next) => wrapper
            .top_0()
            .bottom_0()
            .right(-BUTTON_OFFSET)
            .items_center(),
        (CarouselOrientation::Vertical, Side::Previous) => wrapper
            .left_0()
            .right_0()
            .top(-BUTTON_OFFSET)
            .justify_center(),
        (CarouselOrientation::Vertical, Side::Next) => wrapper
            .left_0()
            .right_0()
            .bottom(-BUTTON_OFFSET)
            .justify_center(),
    }
}

/// The chevrons of the previous and the next buttons.
fn chevrons(orientation: CarouselOrientation) -> (IconName, IconName) {
    match orientation {
        CarouselOrientation::Horizontal => (IconName::ChevronLeft, IconName::ChevronRight),
        CarouselOrientation::Vertical => (IconName::ChevronUp, IconName::ChevronDown),
    }
}

fn length(bounds: &Bounds<Pixels>, orientation: CarouselOrientation) -> Pixels {
    match orientation {
        CarouselOrientation::Horizontal => bounds.size.width,
        CarouselOrientation::Vertical => bounds.size.height,
    }
}

fn child_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let carousel = Carousel::new();
        assert_eq!(carousel.index, 0);
        assert_eq!(carousel.orientation, CarouselOrientation::Horizontal);
        assert_eq!(carousel.align, CarouselAlign::Center);
        assert!(carousel.on_change.is_none());
        assert!(carousel.content.is_none());
        assert!(carousel.previous.is_none() && carousel.next.is_none());
        assert_ne!(carousel.id, Carousel::new().id);
        assert_eq!(Carousel::default().index, 0);
        assert_eq!(CarouselContent::new().spacing, px(16.));
        assert_eq!(CarouselItem::new().basis, 1.);
        let previous = CarouselPrevious::new();
        assert_eq!(
            (previous.variant, previous.size),
            (ButtonVariant::Outline, ButtonSize::IconSmall)
        );
        let next = CarouselNext::new();
        assert_eq!(
            (next.variant, next.size),
            (ButtonVariant::Outline, ButtonSize::IconSmall)
        );
    }

    #[test]
    fn setters_store_values() {
        let carousel = Carousel::new()
            .id("slides")
            .index(2)
            .orientation(CarouselOrientation::Vertical)
            .align(CarouselAlign::Start)
            .on_change(|_, _, _| {})
            .child(CarouselContent::new().child(CarouselItem::new()))
            .children([CarouselContent::new().children([CarouselItem::new(), CarouselItem::new()])])
            .child(CarouselPrevious::new())
            .child(CarouselNext::new());
        assert_eq!(carousel.id, ElementId::Name("slides".into()));
        assert_eq!(carousel.index, 2);
        assert_eq!(carousel.orientation, CarouselOrientation::Vertical);
        assert_eq!(carousel.align, CarouselAlign::Start);
        assert!(carousel.on_change.is_some());
        assert_eq!(carousel.content.map(|content| content.items.len()), Some(2));
        assert!(carousel.previous.is_some() && carousel.next.is_some());

        let content = CarouselContent::new().spacing(px(4.));
        assert_eq!(content.spacing, px(4.));
        let item = CarouselItem::new().basis(0.5).child("1");
        assert_eq!((item.basis, item.children.len()), (0.5, 1));
        let previous = CarouselPrevious::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon);
        assert_eq!(
            (previous.variant, previous.size),
            (ButtonVariant::Ghost, ButtonSize::Icon)
        );
        let next = CarouselNext::new()
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::IconLarge);
        assert_eq!(
            (next.variant, next.size),
            (ButtonVariant::Secondary, ButtonSize::IconLarge)
        );
    }

    #[test]
    fn chevrons_follow_orientation() {
        assert_eq!(
            chevrons(CarouselOrientation::Horizontal),
            (IconName::ChevronLeft, IconName::ChevronRight)
        );
        assert_eq!(
            chevrons(CarouselOrientation::Vertical),
            (IconName::ChevronUp, IconName::ChevronDown)
        );
    }
}
