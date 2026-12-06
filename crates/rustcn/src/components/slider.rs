//! shadcn `<Slider>`.

use std::{cell::Cell, panic::Location, rc::Rc};

use gpui::{
    Action, App, Bounds, BoxShadow, Div, DragMoveEvent, ElementId, Empty, EntityId, FocusHandle,
    MouseButton, Pixels, Point, Stateful, StyleRefinement, Window, div, point, prelude::*, px,
    relative, white,
};

use crate::{
    focus::{
        Down, End, Home, Left, PageDown, PageUp, Right, Up, focus_by_pointer, focusable,
        item_handles, shows_ring,
    },
    theme::{ActiveTheme, Theme},
};

mod values;

use values::{KeyMove, closest_thumb, fraction, key_target, move_thumb, pointer_fraction, snap};

/// The side of a thumb (`size-3`).
const THUMB: Pixels = px(12.);

type ChangeHandler = dyn Fn(Vec<f32>, &mut Window, &mut App);

/// The axis of a [`Slider`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// An input where the user selects a value, or several, from within a range. The values are
/// the `value` the caller passes; a press or a drag reports the new values to
/// [`Slider::on_change`]. Its id defaults to the call site of [`Slider::new`].
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: Vec<f32>,
    min: f32,
    max: f32,
    step: f32,
    orientation: SliderOrientation,
    disabled: bool,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
}

/// What a slider keeps between renders: the bounds of its control and the thumb that the last
/// press picked.
#[derive(Default)]
struct SliderState {
    control: Rc<Cell<Bounds<Pixels>>>,
    active: Rc<Cell<usize>>,
}

/// The value of an active drag of a slider: the state entity of the slider.
#[derive(Clone, Copy)]
struct SliderDrag {
    slider: EntityId,
}

/// What a press or a drag needs to turn a pointer position into new values.
#[derive(Clone)]
struct Pointer {
    values: Vec<f32>,
    min: f32,
    max: f32,
    step: f32,
    orientation: SliderOrientation,
    on_change: Option<Rc<ChangeHandler>>,
}

impl_styled!(Slider);

impl Default for Slider {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Slider {
    /// Creates an enabled horizontal slider from 0 to 100 in steps of 1, identified by its call
    /// site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: Vec::new(),
            min: 0.,
            max: 100.,
            step: 1.,
            orientation: SliderOrientation::default(),
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which keys the internal state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the values, one thumb per value. Without values, thumbs show at `min` and `max`.
    pub fn value(mut self, value: impl IntoIterator<Item = f32>) -> Self {
        self.value = value.into_iter().collect();
        self
    }

    /// Sets the value at the start of the track.
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// Sets the value at the end of the track.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// Sets the step the values snap to.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Sets the axis of the slider.
    pub fn orientation(mut self, orientation: SliderOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Shows the slider half transparent and ignores presses and drags.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with all the new values when a press or a drag moves a thumb.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<f32>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| SliderState::default());
        let slider = state.entity_id();
        let SliderState { control, active } = state.read(cx);
        let (bounds, active) = (control.clone(), active.clone());
        let values = self.shown_values();
        let handles = item_handles(&self.id, values.len(), window, cx);
        let rings: Vec<bool> = handles
            .iter()
            .map(|handle| shows_ring(handle, window, cx))
            .collect();
        let theme = cx.theme();
        let mut root = self.root(bounds.clone());
        root.style().refine(&self.style);
        let pointer = self.pointer(values.clone());
        let thumbs = self.thumbs(&values, &handles, &rings, &pointer, theme);
        let parts = self.parts(&values, thumbs, theme);
        root.child(self.interactive(parts, pointer, handles, slider, bounds, active))
    }
}

impl Slider {
    /// The values the thumbs show: `value`, or `min` and `max` when it is empty.
    fn shown_values(&self) -> Vec<f32> {
        if self.value.is_empty() {
            vec![self.min, self.max]
        } else {
            self.value.clone()
        }
    }

    /// The root, filling the width (horizontal) or the height (vertical) of its parent. It
    /// stores the bounds of the control after each layout.
    fn root(&self, control: Rc<Cell<Bounds<Pixels>>>) -> Stateful<Div> {
        let root = div()
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(bounds) = bounds.first() {
                    control.set(*bounds);
                }
            })
            .id(self.id.clone())
            .flex();
        match self.orientation {
            SliderOrientation::Horizontal => root.w_full(),
            SliderOrientation::Vertical => root.h_full(),
        }
    }

    /// One thumb per value. Unless the slider is disabled, each thumb is focusable, moved by
    /// the keys and ringed while the keyboard focuses it.
    fn thumbs(
        &self,
        values: &[f32],
        handles: &[FocusHandle],
        rings: &[bool],
        pointer: &Pointer,
        theme: &Theme,
    ) -> Vec<Stateful<Div>> {
        values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let id = ElementId::NamedChild(
                    Box::new(self.id.clone()),
                    format!("thumb-{index}").into(),
                );
                let thumb = thumb(
                    id,
                    theme,
                    self.orientation,
                    fraction(*value, self.min, self.max),
                );
                let thumb = hoverable(thumb, theme, self.disabled);
                if self.disabled {
                    return thumb;
                }
                keyed(
                    focusable(thumb, &handles[index].clone().tab_stop(true)),
                    pointer,
                    index,
                )
                .when(rings[index], |thumb| thumb.shadow(ring(theme)))
            })
            .collect()
    }

    /// The control with its track, its range and the thumbs.
    fn parts(&self, values: &[f32], thumbs: Vec<Stateful<Div>>, theme: &Theme) -> Stateful<Div> {
        let span = range_span(values, self.min, self.max);
        control(self.orientation, self.disabled)
            .id(ElementId::NamedChild(
                Box::new(self.id.clone()),
                "control".into(),
            ))
            .child(track(theme, self.orientation).child(range(theme, self.orientation, span)))
            .child(thumb_lane(self.orientation).children(thumbs))
    }

    fn pointer(&self, values: Vec<f32>) -> Pointer {
        Pointer {
            values,
            min: self.min,
            max: self.max,
            step: self.step,
            orientation: self.orientation,
            on_change: self.on_change.clone(),
        }
    }

    /// The control that moves and focuses the closest thumb on a press and moves the pressed
    /// thumb on a drag, unless the slider is disabled.
    fn interactive(
        &self,
        control: Stateful<Div>,
        pointer: Pointer,
        handles: Vec<FocusHandle>,
        slider: EntityId,
        bounds: Rc<Cell<Bounds<Pixels>>>,
        active: Rc<Cell<usize>>,
    ) -> Stateful<Div> {
        if self.disabled {
            return control;
        }
        let dragged = (pointer.clone(), active.clone());
        control
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                pointer.press(event.position, bounds.get(), &active, window, cx);
                focus_by_pointer(&handles[active.get()], window, cx);
            })
            .on_drag(SliderDrag { slider }, |_, _, _, cx| cx.new(|_| Empty))
            .on_drag_move::<SliderDrag>(move |event, window, cx| {
                follow_drag(&dragged.0, slider, dragged.1.get(), event, window, cx)
            })
    }
}

impl Pointer {
    /// The snapped value under `position`.
    fn target(&self, position: Point<Pixels>, bounds: Bounds<Pixels>) -> f32 {
        let fraction = pointer_fraction(position, bounds, self.orientation, THUMB);
        snap(
            self.min + fraction * (self.max - self.min),
            self.min,
            self.max,
            self.step,
        )
    }

    /// Moves the thumb closest to the pointer there and remembers it for the drag.
    fn press(
        &self,
        position: Point<Pixels>,
        bounds: Bounds<Pixels>,
        active: &Cell<usize>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let target = self.target(position, bounds);
        let index = closest_thumb(&self.values, target);
        active.set(index);
        self.move_to(index, target, window, cx);
    }

    /// Moves the thumb `index` by a key.
    fn key_move(&self, index: usize, movement: KeyMove, window: &mut Window, cx: &mut App) {
        let target = key_target(self.values[index], movement, self.min, self.max, self.step);
        self.move_to(index, target, window, cx);
    }

    /// Reports the values with the thumb `index` at `target` when they changed.
    fn move_to(&self, index: usize, target: f32, window: &mut Window, cx: &mut App) {
        let moved = move_thumb(&self.values, index, target);
        if moved == self.values {
            return;
        }
        if let Some(handler) = &self.on_change {
            handler(moved, window, cx);
        }
    }
}

/// The keys of a focused thumb: the arrows move it by a step, Page Up and Page Down by ten
/// steps, Home and End to the ends.
fn keyed(thumb: Stateful<Div>, pointer: &Pointer, index: usize) -> Stateful<Div> {
    let thumb = on_key::<Left>(thumb, pointer, index, KeyMove::Steps(-1.));
    let thumb = on_key::<Down>(thumb, pointer, index, KeyMove::Steps(-1.));
    let thumb = on_key::<Right>(thumb, pointer, index, KeyMove::Steps(1.));
    let thumb = on_key::<Up>(thumb, pointer, index, KeyMove::Steps(1.));
    let thumb = on_key::<PageDown>(thumb, pointer, index, KeyMove::Steps(-10.));
    let thumb = on_key::<PageUp>(thumb, pointer, index, KeyMove::Steps(10.));
    let thumb = on_key::<Home>(thumb, pointer, index, KeyMove::Min);
    on_key::<End>(thumb, pointer, index, KeyMove::Max)
}

fn on_key<A: Action>(
    thumb: Stateful<Div>,
    pointer: &Pointer,
    index: usize,
    movement: KeyMove,
) -> Stateful<Div> {
    let pointer = pointer.clone();
    thumb.on_action(move |_: &A, window, cx| pointer.key_move(index, movement, window, cx))
}

/// Moves the pressed thumb to the pointer when the drag belongs to this slider.
fn follow_drag(
    pointer: &Pointer,
    slider: EntityId,
    active: usize,
    event: &DragMoveEvent<SliderDrag>,
    window: &mut Window,
    cx: &mut App,
) {
    if event.drag(cx).slider != slider {
        return;
    }
    let target = pointer.target(event.event.position, event.bounds);
    pointer.move_to(active, target, window, cx);
}

/// The start and the end of the range on the track, as fractions: from the start of the track
/// to the only thumb, or from the first to the last thumb.
fn range_span(values: &[f32], min: f32, max: f32) -> (f32, f32) {
    match values {
        [] => (0., 0.),
        [value] => (0., fraction(*value, min, max)),
        [first, .., last] => (fraction(*first, min, max), fraction(*last, min, max)),
    }
}

/// The control: a 12px band along the track that takes the presses, with negative margins so
/// that the slider takes only the 4px of the track in the layout.
fn control(orientation: SliderOrientation, disabled: bool) -> Div {
    let control = div().relative().flex().items_center();
    let control = match orientation {
        SliderOrientation::Horizontal => control.w_full().h(THUMB).my(px(-4.)),
        SliderOrientation::Vertical => control
            .flex_col()
            .h_full()
            .min_h(px(160.))
            .w(THUMB)
            .mx(px(-4.)),
    };
    control.when(disabled, |control| control.opacity(0.5))
}

/// The `.cn-slider-track`: a 4px muted bar along the control.
fn track(theme: &Theme, orientation: SliderOrientation) -> Div {
    let track = div()
        .relative()
        .flex_grow()
        .overflow_hidden()
        .bg(theme.muted)
        .rounded_full();
    match orientation {
        SliderOrientation::Horizontal => track.h_1().w_full(),
        SliderOrientation::Vertical => track.h_full().w_1(),
    }
}

/// The `.cn-slider-range`: the primary part of the track between `span.0` and `span.1`.
fn range(theme: &Theme, orientation: SliderOrientation, span: (f32, f32)) -> Div {
    let (start, end) = span;
    let range = div().absolute().bg(theme.primary);
    match orientation {
        SliderOrientation::Horizontal => range
            .top_0()
            .h_full()
            .left(relative(start))
            .w(relative(end - start)),
        SliderOrientation::Vertical => range
            .left_0()
            .w_full()
            .bottom(relative(start))
            .h(relative(end - start)),
    }
}

/// The box the thumbs move in: the control less one thumb length, so that a thumb at a
/// fraction stays inside the track at both ends.
fn thumb_lane(orientation: SliderOrientation) -> Div {
    let lane = div().absolute();
    match orientation {
        SliderOrientation::Horizontal => lane.top_0().bottom_0().left_0().right(THUMB),
        SliderOrientation::Vertical => lane.left_0().right_0().top(THUMB).bottom_0(),
    }
}

/// The `.cn-slider-thumb`: a 12px white circle with a ring border, at `fraction` of its lane.
fn thumb(
    id: ElementId,
    theme: &Theme,
    orientation: SliderOrientation,
    fraction: f32,
) -> Stateful<Div> {
    let thumb = div()
        .id(id)
        .absolute()
        .flex_none()
        .size(THUMB)
        .rounded_full()
        .border_1()
        .border_color(theme.ring)
        .bg(white());
    match orientation {
        SliderOrientation::Horizontal => thumb.top_0().left(relative(fraction)),
        SliderOrientation::Vertical => thumb.left_0().bottom(relative(fraction)),
    }
}

/// Adds the ring of a hovered or pressed thumb, unless the slider is disabled.
fn hoverable(thumb: Stateful<Div>, theme: &Theme, disabled: bool) -> Stateful<Div> {
    if disabled {
        return thumb;
    }
    let shadow = ring(theme);
    let active = shadow.clone();
    thumb
        .hover(move |style| style.shadow(shadow))
        .active(move |style| style.shadow(active))
}

/// The `ring-3 ring-ring/50` of a hovered or pressed thumb.
fn ring(theme: &Theme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.ring.opacity(0.5),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3.),
    }]
}

#[cfg(test)]
mod tests {
    use gpui::AbsoluteLength;

    use super::*;

    #[test]
    fn defaults() {
        let slider = Slider::new();
        assert!(slider.value.is_empty());
        assert_eq!((slider.min, slider.max, slider.step), (0., 100., 1.));
        assert_eq!(slider.orientation, SliderOrientation::Horizontal);
        assert!(!slider.disabled);
        assert!(slider.on_change.is_none());
        let slider = Slider::default();
        assert_eq!((slider.min, slider.max, slider.step), (0., 100., 1.));
    }

    #[test]
    fn setters_store_values() {
        let slider = Slider::new()
            .id("volume")
            .value([25., 50.])
            .min(10.)
            .max(60.)
            .step(5.)
            .orientation(SliderOrientation::Vertical)
            .disabled(true)
            .on_change(|_, _, _| {});
        assert_eq!(slider.id, ElementId::Name("volume".into()));
        assert_eq!(slider.value, [25., 50.]);
        assert_eq!((slider.min, slider.max, slider.step), (10., 60., 5.));
        assert_eq!(slider.orientation, SliderOrientation::Vertical);
        assert!(slider.disabled);
        assert!(slider.on_change.is_some());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Slider::new();
        let second = Slider::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn values_default_to_min_and_max() {
        assert_eq!(Slider::new().min(10.).max(20.).shown_values(), [10., 20.]);
        assert_eq!(Slider::new().value([75.]).shown_values(), [75.]);
    }

    #[test]
    fn range_starts_at_the_track_start_for_one_value() {
        assert_eq!(range_span(&[75.], 0., 100.), (0., 0.75));
    }

    #[test]
    fn range_spans_from_the_first_to_the_last_thumb() {
        assert_eq!(range_span(&[25., 50.], 0., 100.), (0.25, 0.5));
        assert_eq!(range_span(&[10., 20., 70.], 0., 100.), (0.1, 0.7));
    }

    #[test]
    fn parts_use_theme_tokens() {
        let full = Some(AbsoluteLength::Pixels(px(9999.)));
        for theme in [Theme::light(), Theme::dark()] {
            for orientation in [SliderOrientation::Horizontal, SliderOrientation::Vertical] {
                let mut track = track(&theme, orientation);
                assert_eq!(track.style().background, Some(theme.muted.into()));
                assert_eq!(track.style().corner_radii.top_left, full);
                let mut range = range(&theme, orientation, (0., 0.5));
                assert_eq!(range.style().background, Some(theme.primary.into()));
                let mut thumb = thumb("thumb".into(), &theme, orientation, 0.5);
                let style = thumb.style();
                assert_eq!(style.size.width, Some(THUMB.into()));
                assert_eq!(style.size.height, Some(THUMB.into()));
                assert_eq!(style.border_widths.left, Some(px(1.).into()));
                assert_eq!(style.border_color, Some(theme.ring));
                assert_eq!(style.background, Some(white().into()));
                assert_eq!(style.corner_radii.top_left, full);
            }
        }
    }

    #[test]
    fn thumb_ring_is_3px_at_half_opacity() {
        let theme = Theme::light();
        let ring = ring(&theme);
        assert_eq!(ring.len(), 1);
        assert_eq!(ring[0].spread_radius, px(3.));
        assert_eq!(ring[0].blur_radius, px(0.));
        assert_eq!(ring[0].color, theme.ring.opacity(0.5));
    }

    #[test]
    fn disabled_control_is_half_transparent() {
        for orientation in [SliderOrientation::Horizontal, SliderOrientation::Vertical] {
            assert_eq!(control(orientation, true).style().opacity, Some(0.5));
            assert_eq!(control(orientation, false).style().opacity, None);
        }
    }
}
