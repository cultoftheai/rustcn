//! shadcn `<Tooltip>`: a popup that shows information about an element while the pointer
//! hovers over it.

use std::{cell::Cell, panic::Location, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, Canvas, Div, ElementId, Entity, Hsla, PathBuilder, Pixels, Point,
    Size, Stateful, StyleRefinement, Window, anchored, canvas, div, prelude::*, px,
};

use crate::components::hover_card::{bounds_changed, size_changed};
use crate::flip::MARGIN;
use crate::overlay::top_layer;
use crate::theme::{ActiveTheme, Theme};

mod lifecycle;
mod placement;

use lifecycle::{Event, TooltipState, fade, feed};
use placement::{Placement, arrow, fitted, origin};

/// The `max-w-xs` of the popup.
const MAX_WIDTH: Pixels = px(320.);

/// Side of the trigger the tooltip opens on.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipSide {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

/// Alignment of the tooltip along the side of the trigger.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipAlign {
    Start,
    #[default]
    Center,
    End,
}

/// A popup that opens next to its trigger while the pointer hovers over it, and closes when
/// the pointer leaves or presses the trigger. It keeps its open state itself, keyed by its id;
/// set [`Tooltip::id`] when creating tooltips in a loop. The children are the content of the
/// tooltip, and the style attributes style the tooltip.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    trigger: Option<AnyElement>,
    delay: Duration,
    side: TooltipSide,
    align: TooltipAlign,
    side_offset: Pixels,
    align_offset: Pixels,
    has_kbd: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Tooltip);
impl_parent_element!(Tooltip);

impl Default for Tooltip {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Tooltip {
    /// Creates a tooltip without trigger, identified by its call site, that opens at once,
    /// 4px above the trigger and centered on it.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            trigger: None,
            delay: Duration::ZERO,
            side: TooltipSide::default(),
            align: TooltipAlign::default(),
            side_offset: px(4.),
            align_offset: px(0.),
            has_kbd: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the open state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the element that opens the tooltip when the pointer hovers over it.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets how long the pointer rests on the trigger before the tooltip opens.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets the side of the trigger the tooltip opens on.
    pub fn side(mut self, side: TooltipSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the alignment of the tooltip along the side of the trigger.
    pub fn align(mut self, align: TooltipAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the gap between the trigger and the tooltip.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// Sets the inset of a tooltip aligned to the start or the end of the trigger.
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    /// The content ends with a Kbd: 6px right padding instead of 12px.
    pub fn has_kbd(mut self, has_kbd: bool) -> Self {
        self.has_kbd = has_kbd;
        self
    }
}

impl RenderOnce for Tooltip {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| TooltipState::new());
        let trigger_bounds = state.read(cx).trigger_bounds.clone();
        let wrapper = trigger_wrapper(&self.id, &state, self.delay)
            .children(self.trigger.take())
            .child(trigger_probe(trigger_bounds));
        wrapper.children(self.popup(&state, window, cx))
    }
}

impl Tooltip {
    /// The popup above the page while it is shown: at its place next to the trigger once the
    /// trigger and the popup are measured, and invisible until then.
    fn popup(
        self,
        state: &Entity<TooltipState>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let tooltip = state.read(cx);
        let phase = tooltip.phase();
        if !phase.shows_popup() {
            return None;
        }
        let (trigger, measured) = (tooltip.trigger_bounds.get(), tooltip.popup_size.clone());
        let popup_size = measured.get();
        let viewport = window.viewport_size();
        let placed = trigger.zip(popup_size).map(|(trigger, popup)| {
            let placement = fitted(self.placement(), trigger, popup, viewport);
            (placement.side, origin(placement, trigger, popup))
        });
        let position = placed.map(|(_, position)| position);
        let id = self.id.clone();
        let side = placed.map_or(self.side, |(side, _)| side);
        let colors = colors(cx.theme());
        let popup = self
            .content(colors, reaches_max_width(popup_size), cx.theme())
            .child(popup_probe(measured))
            .child(arrow_canvas(side, colors.background));
        let popup = fade(&id, popup, phase);
        let popup = match position {
            Some(_) => popup,
            None => {
                window.request_animation_frame();
                div().opacity(0.).child(popup).into_any_element()
            }
        };
        Some(above_page(position.unwrap_or_default(), popup))
    }

    fn placement(&self) -> Placement {
        Placement {
            side: self.side,
            align: self.align,
            side_offset: self.side_offset,
            align_offset: self.align_offset,
        }
    }

    /// The popup box with the content, before its probe and arrow. Once it is measured at its
    /// maximum width, it gets that width and block layout, so that its children take that
    /// width and GPUI wraps their text: a flex item cannot be narrower than its unwrapped text.
    fn content(self, colors: TooltipColors, wraps: bool, theme: &Theme) -> Div {
        let mut popup = div()
            .relative()
            .flex()
            .items_center()
            .gap_1p5()
            .max_w(MAX_WIDTH)
            .when(wraps, |popup| popup.block().w(MAX_WIDTH))
            .rounded(theme.radius_md)
            .px_3()
            .pr(right_padding(self.has_kbd))
            .py_1p5()
            .text_size(theme.text_xs)
            .line_height(px(16.))
            .bg(colors.background)
            .text_color(colors.foreground);
        popup.style().refine(&self.style);
        popup.children(self.children)
    }
}

/// Whether the measured popup is as wide as `MAX_WIDTH`: its content is wider and wraps.
fn reaches_max_width(popup: Option<Size<Pixels>>) -> bool {
    popup.is_some_and(|popup| popup.width >= MAX_WIDTH - px(0.5))
}

/// The right padding of the popup: `pr-1.5` when its content ends with a Kbd, `px-3`
/// otherwise.
fn right_padding(has_kbd: bool) -> Pixels {
    if has_kbd { px(6.) } else { px(12.) }
}

/// The colors of the popup: `bg-foreground text-background`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TooltipColors {
    background: Hsla,
    foreground: Hsla,
}

fn colors(theme: &Theme) -> TooltipColors {
    TooltipColors {
        background: theme.foreground,
        foreground: theme.background,
    }
}

/// The element around the trigger that tracks the pointer and its presses. It adds no size or
/// style, and lets the trigger get its clicks.
fn trigger_wrapper(id: &ElementId, state: &Entity<TooltipState>, delay: Duration) -> Stateful<Div> {
    let (hover_state, press_state) = (state.clone(), state.clone());
    div()
        .id(id.clone())
        .relative()
        .on_hover(move |hovered, window, cx| {
            let event = if *hovered { Event::Enter } else { Event::Leave };
            feed(&hover_state, event, delay, window, cx)
        })
        .capture_any_mouse_down(move |_, window, cx| {
            feed(&press_state, Event::Press, delay, window, cx)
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

/// An empty layer over the popup that stores its size and asks for a new frame when it
/// changes.
fn popup_probe(stored: Rc<Cell<Option<Size<Pixels>>>>) -> Canvas<()> {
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

/// A layer over the popup that paints the arrow, which sticks out of the edge that faces the
/// trigger.
fn arrow_canvas(side: TooltipSide, color: Hsla) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let corners = arrow(side, bounds.size).map(|corner| bounds.origin + corner);
            paint_triangle(corners, color, window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn paint_triangle(corners: [Point<Pixels>; 3], color: Hsla, window: &mut Window) {
    let [first, second, tip] = corners;
    let mut builder = PathBuilder::fill();
    builder.move_to(first);
    builder.line_to(second);
    builder.line_to(tip);
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

/// Draws the popup above the rest of the window at `position`, kept 5px inside the window
/// like Base UI's `collisionPadding`.
fn above_page(position: Point<Pixels>, popup: AnyElement) -> AnyElement {
    top_layer(
        anchored()
            .position(position)
            .snap_to_window_with_margin(MARGIN)
            .child(popup),
    )
    .with_priority(1)
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let tooltip = Tooltip::new()
            .id("save")
            .trigger("Hover")
            .delay(Duration::from_millis(500))
            .side(TooltipSide::Left)
            .align(TooltipAlign::Start)
            .side_offset(px(8.))
            .align_offset(px(2.))
            .has_kbd(true)
            .child("Content");
        assert_eq!(tooltip.id, ElementId::Name("save".into()));
        assert!(tooltip.trigger.is_some());
        assert_eq!(tooltip.delay, Duration::from_millis(500));
        assert_eq!(tooltip.side, TooltipSide::Left);
        assert_eq!(tooltip.align, TooltipAlign::Start);
        assert_eq!(tooltip.side_offset, px(8.));
        assert_eq!(tooltip.align_offset, px(2.));
        assert!(tooltip.has_kbd);
        assert_eq!(tooltip.children.len(), 1);
    }

    #[test]
    fn defaults_follow_shadcn() {
        let tooltip = Tooltip::new();
        assert_eq!(tooltip.delay, Duration::ZERO);
        assert_eq!(tooltip.side, TooltipSide::Top);
        assert_eq!(tooltip.align, TooltipAlign::Center);
        assert_eq!(tooltip.side_offset, px(4.));
        assert_eq!(tooltip.align_offset, px(0.));
        assert!(!tooltip.has_kbd);
        assert!(tooltip.trigger.is_none());
        assert!(tooltip.children.is_empty());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Tooltip::new();
        let second = Tooltip::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn popup_at_max_width_wraps() {
        assert!(!reaches_max_width(None));
        assert!(!reaches_max_width(Some(gpui::size(px(120.), px(28.)))));
        assert!(reaches_max_width(Some(gpui::size(px(320.), px(28.)))));
    }

    #[test]
    fn kbd_content_has_6px_right_padding() {
        assert_eq!(right_padding(false), px(12.));
        assert_eq!(right_padding(true), px(6.));
    }

    #[test]
    fn colors_invert_foreground_and_background() {
        for theme in [Theme::light(), Theme::dark()] {
            let colors = colors(&theme);
            assert_eq!(colors.background, theme.foreground);
            assert_eq!(colors.foreground, theme.background);
        }
    }
}
