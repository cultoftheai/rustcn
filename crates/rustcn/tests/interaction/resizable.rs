//! Window tests of `ResizablePanelGroup`.

use gpui::{
    Bounds, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup};

use crate::support::{open_window, rerender};

fn content(selector: &'static str) -> impl IntoElement {
    div().debug_selector(move || selector.into()).size_full()
}

fn panel(size: f32, selector: &'static str) -> ResizablePanel {
    ResizablePanel::new()
        .default_size(size)
        .child(content(selector))
}

fn two_panels(orientation: ResizableOrientation, first: f32, second: f32) -> ResizablePanelGroup {
    ResizablePanelGroup::new()
        .orientation(orientation)
        .child(panel(first, "first"))
        .child(ResizableHandle::new())
        .child(panel(second, "second"))
}

fn in_box(
    cx: &mut TestAppContext,
    group: impl Fn() -> ResizablePanelGroup + 'static,
) -> &mut VisualTestContext {
    open_window(cx, move |_, _| {
        div()
            .w(px(400.))
            .h(px(200.))
            .child(group())
            .into_any_element()
    })
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("element was not rendered")
}

fn assert_near(actual: Pixels, expected: f32, tolerance: f32) {
    assert!(
        (actual - px(expected)).abs() <= px(tolerance),
        "{actual:?} is not within {tolerance}px of {expected}px"
    );
}

fn drag(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, to: gpui::Point<Pixels>) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    let nudge = from
        + point(
            if from.x == to.x { px(0.) } else { px(5.) },
            if from.y == to.y { px(0.) } else { px(5.) },
        );
    cx.simulate_mouse_move(nudge, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn horizontal_group_places_panels_side_by_side(cx: &mut TestAppContext) {
    let cx = in_box(cx, || {
        two_panels(ResizableOrientation::Horizontal, 50., 50.)
    });
    let (first, second) = (bounds(cx, "first"), bounds(cx, "second"));
    assert!(second.left() >= first.right());
    assert_eq!(first.top(), second.top());
    assert_eq!(first.size.height, px(200.));
    assert_eq!(second.size.height, px(200.));
}

#[gpui::test]
fn vertical_group_stacks_panels(cx: &mut TestAppContext) {
    let cx = in_box(cx, || two_panels(ResizableOrientation::Vertical, 50., 50.));
    let (first, second) = (bounds(cx, "first"), bounds(cx, "second"));
    assert!(second.top() >= first.bottom());
    assert_eq!(first.left(), second.left());
    assert_eq!(first.size.width, px(400.));
    assert_eq!(second.size.width, px(400.));
}

#[gpui::test]
fn panels_share_the_group_by_default_size(cx: &mut TestAppContext) {
    let cx = in_box(cx, || {
        two_panels(ResizableOrientation::Horizontal, 25., 75.)
    });
    assert_near(bounds(cx, "first").size.width, 99.75, 0.5);
    assert_near(bounds(cx, "second").size.width, 299.25, 0.5);
}

#[gpui::test]
fn dragging_handle_resizes_adjacent_panels(cx: &mut TestAppContext) {
    let cx = in_box(cx, || {
        two_panels(ResizableOrientation::Horizontal, 25., 75.)
    });
    let first = bounds(cx, "first");
    let start = point(first.right() + px(0.5), px(100.));
    drag(cx, start, point(px(200.), px(100.)));
    assert_near(bounds(cx, "first").size.width, 199.5, 1.);
    assert_near(bounds(cx, "second").size.width, 199.5, 1.);
    rerender(cx);
    assert_near(bounds(cx, "first").size.width, 199.5, 1.);
    assert_near(bounds(cx, "second").size.width, 199.5, 1.);
}

#[gpui::test]
fn dragging_nested_handle_resizes_only_its_group(cx: &mut TestAppContext) {
    let cx = in_box(cx, || {
        ResizablePanelGroup::new()
            .child(panel(50., "left"))
            .child(ResizableHandle::new())
            .child(ResizablePanel::new().default_size(50.).child(two_panels(
                ResizableOrientation::Vertical,
                25.,
                75.,
            )))
    });
    let (left, top) = (bounds(cx, "left"), bounds(cx, "first"));
    assert_near(top.size.width, 199.5, 0.5);
    assert_near(top.size.height, 49.75, 0.5);
    let start = point(top.center().x, top.bottom() + px(0.5));
    drag(cx, start, point(top.center().x, px(100.)));
    assert_near(bounds(cx, "first").size.height, 99.5, 1.);
    assert_near(bounds(cx, "second").size.height, 99.5, 1.);
    assert_eq!(bounds(cx, "left").size.width, left.size.width);
    assert_eq!(bounds(cx, "first").size.width, top.size.width);
}

#[gpui::test]
fn panel_content_fills_panel_height(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .w(px(400.))
            .child(
                ResizablePanelGroup::new()
                    .orientation(ResizableOrientation::Vertical)
                    .min_h(px(200.))
                    .child(panel(25., "first"))
                    .child(ResizableHandle::new())
                    .child(panel(75., "second")),
            )
            .into_any_element()
    });
    assert_near(bounds(cx, "second").size.height, 149.25, 0.5);
}

#[gpui::test]
fn group_style_overrides_size(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .w(px(1000.))
            .child(
                ResizablePanelGroup::new()
                    .max_w(px(384.))
                    .min_h(px(200.))
                    .child(ResizablePanel::new().child(content("first")))
                    .child(ResizableHandle::new())
                    .child(ResizablePanel::new().child(content("second"))),
            )
            .into_any_element()
    });
    let (first, second) = (bounds(cx, "first"), bounds(cx, "second"));
    assert_eq!(second.right() - first.left(), px(384.));
    assert_eq!(first.size.height, px(200.));
}
