//! shadcn `<ScrollArea>` and `<ScrollBar>`: an area that scrolls its content and draws
//! its own thin scrollbars.

use std::{cell::Cell, panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Div, DragMoveEvent, ElementId, Empty, Entity, EntityId, MouseButton,
    Pixels, Point, ScrollHandle, Size, Stateful, StyleRefinement, Window, div, point, prelude::*,
    px, transparent_black,
};

use crate::theme::{ActiveTheme, Theme};

mod geometry;

use geometry::{
    AxisMetrics, Thumb, changed, keeps_wheel, offset_for_thumb_start, thumb, track_click_offset,
};

/// The thickness of a scrollbar (`w-2.5`, `h-2.5`), which is also the side of the corner
/// where two scrollbars meet.
const SCROLLBAR: Pixels = px(10.);

/// The padding of a scrollbar around its thumb (`p-px`).
const SCROLLBAR_PADDING: Pixels = px(1.);

/// An area that scrolls its children vertically, and horizontally with
/// [`ScrollArea::horizontal_scrollbar`]. A scrollbar shows only when the content overflows on
/// its axis. The area keeps its scroll position itself, keyed by its id, which defaults to the
/// call site of [`ScrollArea::new`].
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    horizontal_scrollbar: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The scroll position of an area and what its last render measured.
#[derive(Default)]
struct ScrollAreaState {
    handle: ScrollHandle,
    rendered: Rc<Cell<(AxisMetrics, AxisMetrics)>>,
    grab: Rc<Cell<Pixels>>,
}

/// The direction a scrollbar scrolls in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

/// The value of an active drag of a thumb: the state entity of its area and the axis of its
/// scrollbar.
#[derive(Clone, Copy)]
struct ThumbDrag {
    area: EntityId,
    axis: Axis,
}

/// A scrollbar as the last render drew it.
#[derive(Clone, Copy, Debug)]
struct Bar {
    axis: Axis,
    thumb: Thumb,
    track: Pixels,
    corner: Pixels,
}

impl_styled!(ScrollArea);
impl_parent_element!(ScrollArea);

impl Default for ScrollArea {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollArea {
    /// Creates an empty area with a vertical scrollbar, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            horizontal_scrollbar: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the scroll position.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Adds the horizontal scrollbar and scrolls the content horizontally: shadcn
    /// `<ScrollBar orientation="horizontal" />`.
    pub fn horizontal_scrollbar(mut self, horizontal_scrollbar: bool) -> Self {
        self.horizontal_scrollbar = horizontal_scrollbar;
        self
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ScrollAreaState::default());
        let handle = state.read(cx).handle.clone();
        let measured = metrics(&handle);
        state.read(cx).rendered.set(measured);
        let bars = bars(measured, handle.bounds().size, self.horizontal_scrollbar);
        let mut root = root(self.id.clone(), &state, &bars, cx);
        root.style().refine(&self.style);
        let line_height =
            window.with_text_style(self.style.text.clone(), |window| window.line_height());
        let viewport = viewport(&self.id, &handle, self.horizontal_scrollbar, line_height)
            .children(self.children);
        let grab = state.read(cx).grab.clone();
        let theme = cx.theme();
        let scrollbars = bars
            .iter()
            .map(|bar| interactive_scrollbar(&self.id, *bar, &state, grab.clone(), theme));
        root.child(
            div()
                .relative()
                .size_full()
                .child(viewport)
                .children(scrollbars),
        )
    }
}

impl Axis {
    /// The coordinate of `point` on this axis.
    fn along(self, point: Point<Pixels>) -> Pixels {
        match self {
            Axis::Vertical => point.y,
            Axis::Horizontal => point.x,
        }
    }

    /// `offset` with its coordinate on this axis replaced by `value`.
    fn with(self, offset: Point<Pixels>, value: Pixels) -> Point<Pixels> {
        match self {
            Axis::Vertical => point(offset.x, value),
            Axis::Horizontal => point(value, offset.y),
        }
    }

    /// The start of the track inside the viewport `bounds`, after the 1px padding.
    fn track_origin(self, bounds: Bounds<Pixels>) -> Pixels {
        self.along(bounds.origin) + SCROLLBAR_PADDING
    }

    /// The metrics of this axis among the vertical and horizontal ones.
    fn of(self, metrics: (AxisMetrics, AxisMetrics)) -> AxisMetrics {
        match self {
            Axis::Vertical => metrics.0,
            Axis::Horizontal => metrics.1,
        }
    }

    fn name(self, part: &str) -> String {
        match self {
            Axis::Vertical => format!("vertical-{part}"),
            Axis::Horizontal => format!("horizontal-{part}"),
        }
    }
}

/// The vertical and horizontal metrics of the viewport tracked by `handle`.
fn metrics(handle: &ScrollHandle) -> (AxisMetrics, AxisMetrics) {
    let size = handle.bounds().size;
    let max_offset = handle.max_offset();
    let offset = handle.offset();
    (
        AxisMetrics {
            viewport: size.height,
            max_offset: max_offset.height,
            offset: offset.y,
        },
        AxisMetrics {
            viewport: size.width,
            max_offset: max_offset.width,
            offset: offset.x,
        },
    )
}

/// The scrollbars to draw: the vertical one when the content is taller than the viewport,
/// the horizontal one when it is enabled and the content is wider.
fn bars(
    metrics: (AxisMetrics, AxisMetrics),
    viewport: Size<Pixels>,
    horizontal_scrollbar: bool,
) -> Vec<Bar> {
    let vertical = thumb(metrics.0, viewport.height).is_some();
    let horizontal = horizontal_scrollbar && thumb(metrics.1, viewport.width).is_some();
    let (vertical_track, horizontal_track) = tracks(viewport, vertical, horizontal);
    let corner = if vertical && horizontal {
        SCROLLBAR
    } else {
        px(0.)
    };
    [
        (vertical, Axis::Vertical, vertical_track),
        (horizontal, Axis::Horizontal, horizontal_track),
    ]
    .into_iter()
    .filter(|(shown, _, _)| *shown)
    .filter_map(|(_, axis, track)| {
        thumb(axis.of(metrics), track).map(|thumb| Bar {
            axis,
            thumb,
            track,
            corner,
        })
    })
    .collect()
}

/// The vertical and horizontal track lengths inside `viewport`: the scrollbar length minus
/// its padding, and minus the corner when both scrollbars are shown.
fn tracks(viewport: Size<Pixels>, vertical: bool, horizontal: bool) -> (Pixels, Pixels) {
    let corner = if vertical && horizontal {
        SCROLLBAR
    } else {
        px(0.)
    };
    let padding = SCROLLBAR_PADDING * 2.;
    (
        viewport.height - padding - corner,
        viewport.width - padding - corner,
    )
}

/// The root: it follows the drags of its thumbs, and draws again after a layout that changed
/// what the scrollbars show.
fn root(id: ElementId, state: &Entity<ScrollAreaState>, bars: &[Bar], cx: &App) -> Stateful<Div> {
    let handle = state.read(cx).handle.clone();
    let rendered = state.read(cx).rendered.clone();
    let state = state.clone();
    let bars = bars.to_vec();
    div()
        .on_children_prepainted(move |_, window, _| {
            let (vertical, horizontal) = rendered.get();
            let (measured_vertical, measured_horizontal) = metrics(&handle);
            if changed(vertical, measured_vertical) || changed(horizontal, measured_horizontal) {
                window.request_animation_frame();
            }
        })
        .id(id)
        .on_drag_move::<ThumbDrag>(move |event, _, cx| follow_thumb(&state, &bars, event, cx))
}

/// The viewport that scrolls the children. A horizontal wheel always stops there. A vertical
/// wheel stops there while it scrolls the viewport, and at its edge goes on to the page.
/// `line_height` turns a wheel's lines into pixels as GPUI does when it scrolls the viewport:
/// with the line height around it, not the one of the window.
fn viewport(
    id: &ElementId,
    handle: &ScrollHandle,
    horizontal: bool,
    line_height: Pixels,
) -> Stateful<Div> {
    let mut viewport = div()
        .id(ElementId::NamedChild(
            Box::new(id.clone()),
            "viewport".into(),
        ))
        .size_full()
        .flex()
        .flex_col()
        .track_scroll(handle)
        .overflow_y_scroll()
        .when(horizontal, |viewport| {
            viewport.overflow_x_scroll().items_start()
        });
    viewport.style().restrict_scroll_to_axis = Some(true);
    let handle = handle.clone();
    viewport.on_scroll_wheel(move |event, _, cx| {
        let delta = event.delta.pixel_delta(line_height);
        if keeps_wheel(metrics(&handle).0, delta) {
            cx.stop_propagation();
        }
    })
}

/// A scrollbar with its thumb: a press on the track jumps there, a drag of the thumb scrolls.
fn interactive_scrollbar(
    id: &ElementId,
    bar: Bar,
    state: &Entity<ScrollAreaState>,
    grab: Rc<Cell<Pixels>>,
    theme: &Theme,
) -> Stateful<Div> {
    let named =
        |part: &str| ElementId::NamedChild(Box::new(id.clone()), bar.axis.name(part).into());
    let drag = ThumbDrag {
        area: state.entity_id(),
        axis: bar.axis,
    };
    let thumb = thumb_element(bar.axis, bar.thumb, theme)
        .id(named("thumb"))
        .on_drag(drag, |_, _, _, cx| cx.new(|_| Empty));
    let state = state.clone();
    scrollbar(bar.axis, bar.corner)
        .id(named("scrollbar"))
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            press_scrollbar(&state, &grab, bar, event.position, cx)
        })
        .child(thumb)
}

/// The `.cn-scroll-area-scrollbar` along the right or the bottom edge, ending before the
/// corner.
fn scrollbar(axis: Axis, corner: Pixels) -> Div {
    let scrollbar = div()
        .absolute()
        .flex()
        .p(SCROLLBAR_PADDING)
        .border_color(transparent_black());
    match axis {
        Axis::Vertical => scrollbar
            .top_0()
            .bottom(corner)
            .right_0()
            .w(SCROLLBAR)
            .border_l_1(),
        Axis::Horizontal => scrollbar
            .left_0()
            .right(corner)
            .bottom_0()
            .h(SCROLLBAR)
            .flex_col()
            .border_t_1(),
    }
}

/// The `.cn-scroll-area-thumb`: a rounded bar in the border color at its place on the track.
fn thumb_element(axis: Axis, thumb: Thumb, theme: &Theme) -> Div {
    let element = div().relative().flex_1().bg(theme.border).rounded_full();
    match axis {
        Axis::Vertical => element.h(thumb.length).top(thumb.start),
        Axis::Horizontal => element.w(thumb.length).left(thumb.start),
    }
}

/// A press on the track outside the thumb scrolls so that the thumb is centered on it. A
/// press on the thumb stores where the thumb was grabbed, for the drag that may follow.
fn press_scrollbar(
    state: &Entity<ScrollAreaState>,
    grab: &Cell<Pixels>,
    bar: Bar,
    position: Point<Pixels>,
    cx: &mut App,
) {
    let handle = state.read(cx).handle.clone();
    let pointer = bar.axis.along(position) - bar.axis.track_origin(handle.bounds());
    let max_offset = bar.axis.of(metrics(&handle)).max_offset;
    match track_click_offset(pointer, bar.thumb, bar.track, max_offset) {
        Some(offset) => scroll_to(state, &handle, bar.axis, offset, cx),
        None => grab.set(pointer - bar.thumb.start),
    }
}

/// Scrolls so that the dragged thumb stays under the pointer, when the thumb belongs to this
/// area.
fn follow_thumb(
    state: &Entity<ScrollAreaState>,
    bars: &[Bar],
    event: &DragMoveEvent<ThumbDrag>,
    cx: &mut App,
) {
    let drag = *event.drag(cx);
    if drag.area != state.entity_id() {
        return;
    }
    let Some(bar) = bars.iter().find(|bar| bar.axis == drag.axis) else {
        return;
    };
    let handle = state.read(cx).handle.clone();
    let grab = state.read(cx).grab.get();
    let pointer = drag.axis.along(event.event.position);
    let thumb_start = pointer - drag.axis.track_origin(handle.bounds()) - grab;
    let max_offset = drag.axis.of(metrics(&handle)).max_offset;
    let offset = offset_for_thumb_start(thumb_start, bar.thumb, bar.track, max_offset);
    scroll_to(state, &handle, drag.axis, offset, cx);
}

/// Sets the scroll offset on `axis` and draws again.
fn scroll_to(
    state: &Entity<ScrollAreaState>,
    handle: &ScrollHandle,
    axis: Axis,
    offset: Pixels,
    cx: &mut App,
) {
    handle.set_offset(axis.with(handle.offset(), offset));
    state.update(cx, |_, cx| cx.notify());
}

#[cfg(test)]
mod tests {
    use gpui::{AbsoluteLength, size};

    use super::*;

    #[test]
    fn defaults() {
        let area = ScrollArea::new();
        assert!(!area.horizontal_scrollbar);
        assert!(area.children.is_empty());
        let area = ScrollArea::default();
        assert!(!area.horizontal_scrollbar);
        assert!(area.children.is_empty());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = ScrollArea::new();
        let second = ScrollArea::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn setters_store_values() {
        let area = ScrollArea::new()
            .id("x")
            .horizontal_scrollbar(true)
            .child("a")
            .children(["b", "c"]);
        assert_eq!(area.id, ElementId::Name("x".into()));
        assert!(area.horizontal_scrollbar);
        assert_eq!(area.children.len(), 3);
    }

    #[test]
    fn scrollbar_is_10px_with_1px_padding_and_a_border_thumb() {
        let thumb = Thumb {
            start: px(5.),
            length: px(40.),
        };
        for theme in [Theme::light(), Theme::dark()] {
            let mut vertical = scrollbar(Axis::Vertical, px(0.));
            let style = vertical.style();
            assert_eq!(style.size.width, Some(px(10.).into()));
            assert_eq!(style.padding.left, Some(px(1.).into()));
            assert_eq!(style.padding.top, Some(px(1.).into()));
            assert_eq!(style.border_widths.left, Some(px(1.).into()));
            assert_eq!(style.border_color, Some(transparent_black()));
            let mut horizontal = scrollbar(Axis::Horizontal, px(0.));
            let style = horizontal.style();
            assert_eq!(style.size.height, Some(px(10.).into()));
            assert_eq!(style.padding.left, Some(px(1.).into()));
            assert_eq!(style.border_widths.top, Some(px(1.).into()));
            assert_eq!(style.border_color, Some(transparent_black()));
            for axis in [Axis::Vertical, Axis::Horizontal] {
                let mut element = thumb_element(axis, thumb, &theme);
                let style = element.style();
                assert_eq!(style.background, Some(theme.border.into()), "{axis:?}");
                let full = Some(AbsoluteLength::Pixels(px(9999.)));
                assert_eq!(style.corner_radii.top_left, full, "{axis:?}");
            }
        }
    }

    #[test]
    fn corner_shortens_both_tracks_when_both_scrollbars_show() {
        let viewport = size(px(300.), px(200.));
        assert_eq!(tracks(viewport, true, true), (px(188.), px(288.)));
        assert_eq!(tracks(viewport, true, false), (px(198.), px(298.)));
        assert_eq!(tracks(viewport, false, true), (px(198.), px(298.)));
    }
}
