//! Window tests of `ScrollArea`.

use gpui::{
    Bounds, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollHandle, ScrollWheelEvent,
    TestAppContext, VisualTestContext, div, point, prelude::*, px,
};
use rustcn::ScrollArea;

use crate::support::{measure, open_window, rerender};

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("element was not rendered")
}

fn assert_near(actual: Pixels, expected: Pixels, tolerance: f32) {
    assert!(
        (actual - expected).abs() <= px(tolerance),
        "{actual:?} is not within {tolerance}px of {expected:?}"
    );
}

fn tall_child(height: f32) -> impl IntoElement {
    div()
        .debug_selector(|| "content".into())
        .h(px(height))
        .flex_none()
}

/// A 200x200 area with a 1000px tall child, drawn twice so that its scrollbar shows.
fn tall_area(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "area".into())
            .w(px(200.))
            .h(px(200.))
            .child(ScrollArea::new().size_full().child(tall_child(1000.)))
            .into_any_element()
    });
    rerender(cx);
    cx
}

/// A 200px wide area that scrolls a 1000px wide child horizontally.
fn wide_area(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "area".into())
            .w(px(200.))
            .child(
                ScrollArea::new().horizontal_scrollbar(true).child(
                    div()
                        .debug_selector(|| "content".into())
                        .flex_none()
                        .w(px(1000.))
                        .h(px(50.)),
                ),
            )
            .into_any_element()
    });
    rerender(cx);
    cx
}

fn wheel(cx: &mut VisualTestContext, position: Point<Pixels>, x: f32, y: f32) {
    cx.simulate_event(ScrollWheelEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(x), px(y))),
        ..Default::default()
    });
    cx.run_until_parked();
}

fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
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
fn scroll_area_takes_its_style_size(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        ScrollArea::new()
            .w(px(192.))
            .h(px(288.))
            .child(tall_child(1000.))
            .into_any_element()
    });
    assert_eq!(size.width, px(192.));
    assert_eq!(size.height, px(288.));
}

#[gpui::test]
fn wheel_scrolls_the_content(cx: &mut TestAppContext) {
    let cx = tall_area(cx);
    let start = bounds(cx, "content");
    assert_eq!(start.size.height, px(1000.));
    let center = bounds(cx, "area").center();
    wheel(cx, center, 0., -100.);
    assert_eq!(bounds(cx, "content").top() - start.top(), px(-100.));
}

#[gpui::test]
fn dragging_the_thumb_scrolls_the_content(cx: &mut TestAppContext) {
    let cx = tall_area(cx);
    let area = bounds(cx, "area");
    let from = point(area.right() - px(4.), area.top() + px(1.) + px(20.));
    drag(cx, from, from + point(px(0.), px(79.2)));
    assert_near(bounds(cx, "content").top(), area.top() - px(400.), 1.);
}

#[gpui::test]
fn clicking_the_track_end_scrolls_to_the_end(cx: &mut TestAppContext) {
    let cx = tall_area(cx);
    let area = bounds(cx, "area");
    let position = point(area.right() - px(4.), area.bottom() - px(5.));
    cx.simulate_click(position, Modifiers::none());
    cx.run_until_parked();
    assert_near(bounds(cx, "content").bottom(), area.bottom(), 0.5);
}

#[gpui::test]
fn wheel_scrolls_the_page_once_the_area_is_at_its_edge(cx: &mut TestAppContext) {
    let page = ScrollHandle::new();
    let outer = page.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&outer)
            .child(
                div()
                    .debug_selector(|| "area".into())
                    .w(px(200.))
                    .h(px(200.))
                    .child(ScrollArea::new().size_full().child(tall_child(300.))),
            )
            .child(div().flex_none().h(px(1000.)))
            .into_any_element()
    });
    cx.run_until_parked();
    let start = bounds(cx, "content");
    let center = bounds(cx, "area").center();
    wheel(cx, center, 0., -50.);
    assert_eq!(bounds(cx, "content").top() - start.top(), px(-50.));
    assert_eq!(page.offset().y, px(0.));
    wheel(cx, center, 0., -50.);
    assert_eq!(bounds(cx, "content").top() - start.top(), px(-100.));
    assert_eq!(page.offset().y, px(0.));
    wheel(cx, center, 0., -50.);
    assert_eq!(page.offset().y, px(-50.));
}

#[gpui::test]
fn horizontal_wheel_scrolls_wide_content(cx: &mut TestAppContext) {
    let cx = wide_area(cx);
    let area = bounds(cx, "area");
    assert_eq!(area.size.height, px(50.));
    let start = bounds(cx, "content");
    wheel(cx, area.center(), -100., 0.);
    assert_eq!(bounds(cx, "content").left() - start.left(), px(-100.));
}

#[gpui::test]
fn dragging_the_horizontal_thumb_scrolls_the_content(cx: &mut TestAppContext) {
    let cx = wide_area(cx);
    let area = bounds(cx, "area");
    let from = point(area.left() + px(1.) + px(20.), area.bottom() - px(4.));
    drag(cx, from, from + point(px(79.2), px(0.)));
    assert_near(bounds(cx, "content").left(), area.left() - px(400.), 1.);
}

/// A page that scrolls vertically, with a 200px wide area that scrolls a 1000px wide child.
fn wide_area_on_a_page<'a>(
    cx: &'a mut TestAppContext,
    page: &ScrollHandle,
) -> &'a mut VisualTestContext {
    let outer = page.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&outer)
            .child(div().flex_none().h(px(300.)))
            .child(
                div().debug_selector(|| "area".into()).w(px(200.)).child(
                    ScrollArea::new().horizontal_scrollbar(true).child(
                        div()
                            .debug_selector(|| "content".into())
                            .flex_none()
                            .w(px(1000.))
                            .h(px(50.)),
                    ),
                ),
            )
            .child(div().flex_none().h(px(1000.)))
            .into_any_element()
    });
    rerender(cx);
    cx
}

#[gpui::test]
fn fast_horizontal_wheel_past_the_edge_keeps_the_page_still(cx: &mut TestAppContext) {
    let page = ScrollHandle::new();
    let cx = wide_area_on_a_page(cx, &page);
    page.set_offset(point(px(0.), px(-100.)));
    rerender(cx);
    let center = bounds(cx, "area").center();
    let start = bounds(cx, "content");
    for _ in 0..3 {
        wheel(cx, center, -500., 0.);
        assert_eq!(page.offset().y, px(-100.));
    }
    assert_near(
        bounds(cx, "content").right(),
        bounds(cx, "area").right(),
        0.5,
    );
    for _ in 0..3 {
        wheel(cx, center, 500., 2.);
        assert_eq!(page.offset().y, px(-100.));
    }
    assert_near(bounds(cx, "content").left(), start.left(), 0.5);
}

#[gpui::test]
fn vertical_wheel_over_a_horizontal_area_scrolls_the_page(cx: &mut TestAppContext) {
    let page = ScrollHandle::new();
    let cx = wide_area_on_a_page(cx, &page);
    let center = bounds(cx, "area").center();
    wheel(cx, center, 3., -50.);
    assert_eq!(page.offset().y, px(-50.));
}

/// A mouse wheel scrolls by lines. The page's line height differs from the window's, so the
/// area must turn lines into pixels with the page's, as GPUI does, to see that it is at its edge.
#[gpui::test]
fn line_wheel_over_an_area_at_its_edge_scrolls_the_page(cx: &mut TestAppContext) {
    let page = ScrollHandle::new();
    let outer = page.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&outer)
            .line_height(px(20.))
            .child(
                div().debug_selector(|| "area".into()).w(px(200.)).child(
                    ScrollArea::new()
                        .horizontal_scrollbar(true)
                        .child(tall_child(50.)),
                ),
            )
            .child(div().flex_none().h(px(2000.)))
            .into_any_element()
    });
    rerender(cx);
    let center = bounds(cx, "area").center();
    cx.simulate_event(ScrollWheelEvent {
        position: center,
        delta: ScrollDelta::Lines(point(0., -3.)),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(page.offset().y, px(-60.));
}
