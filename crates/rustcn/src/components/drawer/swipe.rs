//! The swipe of a [`Drawer`](super::Drawer)'s panel toward its edge: drag to dismiss and snap
//! points.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Div, DragMoveEvent, ElementId, Empty, Entity, EntityId, MouseButton, Pixels, Point, Size,
    Stateful, Window, prelude::*, px,
};

use super::{CloseHandler, DrawerSnapPoint, DrawerSwipeDirection};
use crate::components::alert_dialog::lifecycle::Phase;

/// Where the panel goes when a drag ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Release {
    Close,
    Rest(Pixels),
}

/// The value of a drag of a drawer panel, which names the drawer it belongs to.
struct DrawerDrag {
    drawer: EntityId,
}

/// The swipe of one panel, kept while the drawer is in the element tree.
struct SwipeState {
    phase: Phase,
    extent: Rc<Cell<Option<Pixels>>>,
    rest: Option<Pixels>,
    press: Option<Point<Pixels>>,
    drag: Option<Pixels>,
}

/// The swipe of one frame: the measured panel, its resting offsets and its offset from its
/// edge.
#[derive(Clone)]
pub(super) struct Swipe {
    state: Entity<SwipeState>,
    measured: Rc<Cell<Option<Pixels>>>,
    direction: DrawerSwipeDirection,
    extent: Pixels,
    snap_offsets: Rc<[Pixels]>,
    offset: Pixels,
}

impl Swipe {
    /// The swipe of this frame. Entering `Phase::Open` puts the panel back at its first snap
    /// point, or at its edge.
    pub(super) fn sync(
        id: &ElementId,
        phase: Phase,
        direction: DrawerSwipeDirection,
        snap_points: &[DrawerSnapPoint],
        viewport: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let key = ElementId::NamedChild(Box::new(id.clone()), "swipe".into());
        let state = window.use_keyed_state(key, cx, |_, _| SwipeState {
            phase: Phase::Closed,
            extent: Rc::default(),
            rest: None,
            press: None,
            drag: None,
        });
        if state.read(cx).phase != phase {
            state.update(cx, |state, _| enter(state, phase));
        }
        let current = state.read(cx);
        let measured = current.extent.clone();
        let extent = measured.get().unwrap_or_else(|| along(direction, viewport));
        let snap_offsets: Rc<[Pixels]> = snap_points
            .iter()
            .map(|point| snap_offset(*point, extent, viewport.height))
            .collect();
        let rest = current.rest.unwrap_or_else(|| first_rest(&snap_offsets));
        let offset = panel_offset(rest, current.drag.unwrap_or_default(), extent);
        Self {
            state,
            measured,
            direction,
            extent,
            snap_offsets,
            offset,
        }
    }

    /// The extent of the panel along the swipe axis: measured, or the viewport before the first
    /// measurement.
    pub(super) fn extent(&self) -> Pixels {
        self.extent
    }

    /// How far the swipe moves the panel away from its edge.
    pub(super) fn offset(&self) -> Pixels {
        self.offset
    }

    /// The opacity of the overlay, from 0 to 1, for the swiped fraction of the panel.
    pub(super) fn overlay_opacity(&self) -> f32 {
        overlay_opacity(self.offset, self.extent, !self.snap_offsets.is_empty())
    }

    /// Stores the extent of the panel, the only child of `layer`, after each layout, and asks
    /// for a new frame when it changes.
    pub(super) fn measure(&self, layer: Div) -> Div {
        let stored = self.measured.clone();
        let direction = self.direction;
        layer.on_children_prepainted(move |bounds, window, _| {
            let Some(panel) = bounds.first() else {
                return;
            };
            let extent = along(direction, panel.size);
            if stored.get() != Some(extent) {
                stored.set(Some(extent));
                window.request_animation_frame();
            }
        })
    }

    /// Lets the panel be dragged toward its edge. A press without movement stays a click.
    pub(super) fn draggable(
        self,
        panel: Stateful<Div>,
        on_close: Option<CloseHandler>,
    ) -> Stateful<Div> {
        let drawer = self.state.entity_id();
        let (pressed, moved, released, released_out) =
            (self.clone(), self.clone(), self.clone(), self);
        let on_close_out = on_close.clone();
        panel
            .capture_any_mouse_down(move |event, _, cx| {
                if event.button == MouseButton::Left {
                    pressed.press(event.position, cx);
                }
            })
            .on_drag(DrawerDrag { drawer }, |_, _, _, cx| cx.new(|_| Empty))
            .on_drag_move::<DrawerDrag>(move |event, _, cx| moved.follow(event, cx))
            .capture_any_mouse_up(move |event, window, cx| {
                if event.button == MouseButton::Left {
                    released.release(on_close.as_ref(), window, cx);
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                released_out.release(on_close_out.as_ref(), window, cx)
            })
    }

    fn press(&self, position: Point<Pixels>, cx: &mut App) {
        self.state.update(cx, |state, _| {
            state.press = Some(position);
            state.drag = None;
        });
    }

    /// Moves the panel with the pointer when the drag belongs to this drawer.
    fn follow(&self, event: &DragMoveEvent<DrawerDrag>, cx: &mut App) {
        if event.drag(cx).drawer != self.state.entity_id() {
            return;
        }
        let direction = self.direction;
        let position = event.event.position;
        self.state.update(cx, |state, cx| {
            if let Some(start) = state.press {
                state.drag = Some(drag_offset(direction, start, position));
                cx.notify();
            }
        });
    }

    /// Ends a drag: closes the drawer, or puts the panel at its new resting offset.
    fn release(&self, on_close: Option<&CloseHandler>, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        let Some(drag) = state.drag else {
            self.state.update(cx, |state, _| state.press = None);
            return;
        };
        let rest = state.rest.unwrap_or_else(|| first_rest(&self.snap_offsets));
        let offset = panel_offset(rest, drag, self.extent);
        match release(offset, self.extent, &self.snap_offsets) {
            Release::Close => {
                self.state.update(cx, |state, _| state.press = None);
                if let Some(handler) = on_close {
                    handler(window, cx);
                }
            }
            Release::Rest(rest) => self.state.update(cx, |state, cx| {
                state.rest = Some(rest);
                state.press = None;
                state.drag = None;
                cx.notify();
            }),
        }
    }
}

/// The state after entering `phase`: a newly open drawer forgets its last swipe.
fn enter(state: &mut SwipeState, phase: Phase) {
    state.phase = phase;
    if phase == Phase::Open {
        state.rest = None;
        state.press = None;
        state.drag = None;
    }
}

/// The resting offset of a newly open panel: its first snap point, or its edge.
fn first_rest(snap_offsets: &[Pixels]) -> Pixels {
    snap_offsets.first().copied().unwrap_or_default()
}

/// The size of `size` along the swipe axis of `direction`.
fn along(direction: DrawerSwipeDirection, size: Size<Pixels>) -> Pixels {
    match direction {
        DrawerSwipeDirection::Up | DrawerSwipeDirection::Down => size.height,
        DrawerSwipeDirection::Left | DrawerSwipeDirection::Right => size.width,
    }
}

/// How far the pointer moved from `start` toward the edge of `direction`.
fn drag_offset(
    direction: DrawerSwipeDirection,
    start: Point<Pixels>,
    current: Point<Pixels>,
) -> Pixels {
    match direction {
        DrawerSwipeDirection::Down => current.y - start.y,
        DrawerSwipeDirection::Up => start.y - current.y,
        DrawerSwipeDirection::Right => current.x - start.x,
        DrawerSwipeDirection::Left => start.x - current.x,
    }
}

/// The offset of the panel from its edge: never past its open position, never past its extent.
fn panel_offset(rest: Pixels, drag: Pixels, extent: Pixels) -> Pixels {
    (rest + drag).clamp(px(0.), extent)
}

/// Where the panel goes when it is released `offset` away from its edge. Without snap points it
/// closes from half its extent. With snap points it goes to the nearest of them, or closes when
/// the closed position (`extent`) is nearest; a tie picks the smaller offset.
fn release(offset: Pixels, extent: Pixels, snap_offsets: &[Pixels]) -> Release {
    if snap_offsets.is_empty() {
        return if offset >= extent * 0.5 {
            Release::Close
        } else {
            Release::Rest(px(0.))
        };
    }
    let nearest = snap_offsets
        .iter()
        .copied()
        .chain([extent])
        .fold(extent, |best, candidate| {
            let (distance, best_distance) = ((candidate - offset).abs(), (best - offset).abs());
            if distance < best_distance || (distance == best_distance && candidate < best) {
                candidate
            } else {
                best
            }
        });
    if nearest >= extent {
        Release::Close
    } else {
        Release::Rest(nearest)
    }
}

/// The offset of a panel `panel_height` high that shows only the height of `point` above its
/// edge.
fn snap_offset(point: DrawerSnapPoint, panel_height: Pixels, viewport_height: Pixels) -> Pixels {
    let visible = match point {
        DrawerSnapPoint::Fraction(fraction) => viewport_height * fraction,
        DrawerSnapPoint::Height(height) => height,
    };
    panel_height - visible.min(panel_height)
}

/// The opacity of the overlay: `1 - offset / extent`, at least 0.5 with snap points.
fn overlay_opacity(offset: Pixels, extent: Pixels, has_snap_points: bool) -> f32 {
    let min = if has_snap_points { 0.5 } else { 0. };
    let progress = if extent > px(0.) { offset / extent } else { 0. };
    (1. - progress).max(min).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use gpui::{point, size};

    use super::*;

    #[test]
    fn drag_offset_follows_the_direction() {
        let start = point(px(100.), px(100.));
        let current = point(px(130.), px(80.));
        assert_eq!(
            drag_offset(DrawerSwipeDirection::Down, start, current),
            px(-20.)
        );
        assert_eq!(
            drag_offset(DrawerSwipeDirection::Up, start, current),
            px(20.)
        );
        assert_eq!(
            drag_offset(DrawerSwipeDirection::Right, start, current),
            px(30.)
        );
        assert_eq!(
            drag_offset(DrawerSwipeDirection::Left, start, current),
            px(-30.)
        );
    }

    #[test]
    fn panel_offset_stays_inside_the_extent() {
        assert_eq!(panel_offset(px(0.), px(-30.), px(200.)), px(0.));
        assert_eq!(panel_offset(px(50.), px(30.), px(200.)), px(80.));
        assert_eq!(panel_offset(px(50.), px(300.), px(200.)), px(200.));
    }

    #[test]
    fn release_closes_from_half_the_extent() {
        assert_eq!(release(px(99.), px(200.), &[]), Release::Rest(px(0.)));
        assert_eq!(release(px(100.), px(200.), &[]), Release::Close);
        assert_eq!(release(px(0.), px(200.), &[]), Release::Rest(px(0.)));
    }

    #[test]
    fn release_snaps_to_the_nearest_point() {
        let snaps = [px(300.), px(0.)];
        assert_eq!(release(px(100.), px(800.), &snaps), Release::Rest(px(0.)));
        assert_eq!(release(px(200.), px(800.), &snaps), Release::Rest(px(300.)));
        assert_eq!(release(px(150.), px(800.), &snaps), Release::Rest(px(0.)));
        assert_eq!(release(px(600.), px(800.), &snaps), Release::Close);
        assert_eq!(release(px(550.), px(800.), &snaps), Release::Rest(px(300.)));
    }

    #[test]
    fn snap_offset_follows_the_viewport() {
        let height = DrawerSnapPoint::Height(px(496.));
        assert_eq!(snap_offset(height, px(804.), px(900.)), px(308.));
        assert_eq!(snap_offset(height, px(400.), px(496.)), px(0.));
        let full = DrawerSnapPoint::Fraction(1.);
        assert_eq!(snap_offset(full, px(804.), px(900.)), px(0.));
        let half = DrawerSnapPoint::Fraction(0.5);
        assert_eq!(snap_offset(half, px(804.), px(900.)), px(354.));
    }

    #[test]
    fn overlay_opacity_follows_swipe_progress() {
        assert_eq!(overlay_opacity(px(0.), px(200.), false), 1.);
        assert_eq!(overlay_opacity(px(100.), px(200.), false), 0.5);
        assert_eq!(overlay_opacity(px(200.), px(200.), false), 0.);
        assert_eq!(overlay_opacity(px(200.), px(200.), true), 0.5);
    }

    #[test]
    fn extent_is_measured_along_the_swipe_axis() {
        let panel = size(px(300.), px(100.));
        assert_eq!(along(DrawerSwipeDirection::Down, panel), px(100.));
        assert_eq!(along(DrawerSwipeDirection::Left, panel), px(300.));
    }
}
