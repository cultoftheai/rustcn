//! Window tests of `Carousel`.

use gpui::{
    AnyElement, Bounds, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollWheelEvent,
    TestAppContext, TouchPhase, VisualTestContext, div, point, prelude::*, px,
};
use rustcn::{
    Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselOrientation, CarouselPrevious,
};

use crate::support::{Log, open_window, rerender};

fn slides(count: usize, basis: f32) -> Vec<CarouselItem> {
    (0..count)
        .map(|n| {
            CarouselItem::new().basis(basis).child(
                div()
                    .debug_selector(move || format!("slide-{n}"))
                    .w_full()
                    .h(px(40.)),
            )
        })
        .collect()
}

fn horizontal(index: usize) -> Carousel {
    Carousel::new()
        .index(index)
        .child(CarouselContent::new().children(slides(5, 1.)))
        .child(CarouselPrevious::new())
        .child(CarouselNext::new())
}

fn vertical(index: usize) -> Carousel {
    Carousel::new()
        .index(index)
        .orientation(CarouselOrientation::Vertical)
        .child(
            CarouselContent::new()
                .h(px(270.))
                .spacing(px(4.))
                .children(slides(5, 0.5)),
        )
        .child(CarouselPrevious::new())
        .child(CarouselNext::new())
}

/// A carousel built by `carousel` in a 320px box with 60px of padding around it, reporting
/// its changes to the returned log.
fn in_box(
    cx: &mut TestAppContext,
    carousel: impl Fn() -> Carousel + 'static,
) -> (&mut VisualTestContext, Log<usize>) {
    let changes: Log<usize> = Log::default();
    let log = changes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .p(px(60.))
            .child(
                div()
                    .debug_selector(|| "carousel".into())
                    .w(px(320.))
                    .child(carousel().on_change(move |index, _, _| log.borrow_mut().push(index))),
            )
            .into_any_element()
    });
    rerender(cx);
    (cx, changes)
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("element was not rendered")
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
}

fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    let nudge = from + point(px(5.), px(0.));
    cx.simulate_mouse_move(nudge, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

/// One trackpad gesture at `position` that moves `deltas`, event by event.
fn swipe(cx: &mut VisualTestContext, position: Point<Pixels>, deltas: &[Point<Pixels>]) {
    for (ix, delta) in deltas.iter().enumerate() {
        cx.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(*delta),
            touch_phase: if ix == 0 {
                TouchPhase::Started
            } else {
                TouchPhase::Moved
            },
            ..Default::default()
        });
    }
    cx.run_until_parked();
}

/// A horizontal carousel in a box that logs the wheel events reaching it.
fn in_scrolling_box(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log<usize>, Log<()>) {
    let (changes, wheels): (Log<usize>, Log<()>) = (Log::default(), Log::default());
    let (log, page) = (changes.clone(), wheels.clone());
    let cx = open_window(cx, move |_, _| {
        let (log, page) = (log.clone(), page.clone());
        div()
            .p(px(60.))
            .on_scroll_wheel(move |_, _, _| page.borrow_mut().push(()))
            .child(
                div()
                    .debug_selector(|| "carousel".into())
                    .w(px(320.))
                    .child(
                        horizontal(0).on_change(move |index, _, _| log.borrow_mut().push(index)),
                    ),
            )
            .into_any_element()
    });
    rerender(cx);
    (cx, changes, wheels)
}

#[gpui::test]
fn horizontal_swipe_reports_one_neighbor_and_keeps_the_page_still(cx: &mut TestAppContext) {
    let (cx, changes, wheels) = in_scrolling_box(cx);
    let center = bounds(cx, "carousel").center();
    let left = point(px(-15.), px(1.));
    swipe(cx, center, &[left, left, left, left]);
    assert_eq!(*changes.borrow(), vec![1]);
    assert!(wheels.borrow().is_empty());
}

#[gpui::test]
fn vertical_wheel_scrolls_the_page(cx: &mut TestAppContext) {
    let (cx, changes, wheels) = in_scrolling_box(cx);
    let center = bounds(cx, "carousel").center();
    swipe(cx, center, &[point(px(1.), px(-30.))]);
    assert!(changes.borrow().is_empty());
    assert_eq!(wheels.borrow().len(), 1);
}

#[gpui::test]
fn basis_and_spacing_set_the_item_width(cx: &mut TestAppContext) {
    let item = |selector: &'static str, basis: f32, spacing: f32| -> AnyElement {
        Carousel::new()
            .child(
                CarouselContent::new().spacing(px(spacing)).child(
                    CarouselItem::new()
                        .basis(basis)
                        .child(div().debug_selector(move || selector.into()).w_full()),
                ),
            )
            .into_any_element()
    };
    let cx = open_window(cx, move |_, _| {
        div()
            .w(px(320.))
            .child(item("full", 1., 16.))
            .child(item("half", 0.5, 4.))
            .into_any_element()
    });
    assert_eq!(bounds(cx, "full").size.width, px(320.));
    assert_eq!(bounds(cx, "half").size.width, px(158.));
}

#[gpui::test]
fn index_shows_its_slide(cx: &mut TestAppContext) {
    let (window, _) = in_box(cx, || horizontal(2));
    assert_eq!(
        bounds(window, "slide-2").left(),
        bounds(window, "carousel").left()
    );

    let (window, _) = in_box(cx, || horizontal(9));
    assert_eq!(
        bounds(window, "slide-4").left(),
        bounds(window, "carousel").left()
    );
}

#[gpui::test]
fn clicking_next_reports_the_next_index(cx: &mut TestAppContext) {
    let (cx, changes) = in_box(cx, || horizontal(0));
    let carousel = bounds(cx, "carousel");
    click_at(cx, point(carousel.right() + px(34.), carousel.center().y));
    assert_eq!(*changes.borrow(), vec![1]);
}

#[gpui::test]
fn clicking_previous_reports_the_previous_index(cx: &mut TestAppContext) {
    let (cx, changes) = in_box(cx, || horizontal(2));
    let carousel = bounds(cx, "carousel");
    click_at(cx, point(carousel.left() - px(34.), carousel.center().y));
    assert_eq!(*changes.borrow(), vec![1]);
}

#[gpui::test]
fn buttons_ignore_clicks_at_the_ends(cx: &mut TestAppContext) {
    let (window, changes) = in_box(cx, || horizontal(0));
    let carousel = bounds(window, "carousel");
    click_at(
        window,
        point(carousel.left() - px(34.), carousel.center().y),
    );
    assert!(changes.borrow().is_empty());

    let (window, changes) = in_box(cx, || horizontal(4));
    let carousel = bounds(window, "carousel");
    click_at(
        window,
        point(carousel.right() + px(34.), carousel.center().y),
    );
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn arrow_keys_report_neighbor_indexes(cx: &mut TestAppContext) {
    let (window, changes) = in_box(cx, || horizontal(2));
    let center = bounds(window, "carousel").center();
    click_at(window, center);
    window.simulate_keystrokes("right");
    window.simulate_keystrokes("left");
    assert_eq!(*changes.borrow(), vec![3, 1]);

    let (window, changes) = in_box(cx, || horizontal(0));
    let center = bounds(window, "carousel").center();
    click_at(window, center);
    window.simulate_keystrokes("left");
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn dragging_a_third_of_a_slide_reports_the_next_index(cx: &mut TestAppContext) {
    let (cx, changes) = in_box(cx, || horizontal(0));
    let center = bounds(cx, "carousel").center();
    drag(cx, center, center - point(px(110.), px(0.)));
    assert_eq!(*changes.borrow(), vec![1]);
}

#[gpui::test]
fn short_drag_keeps_the_index(cx: &mut TestAppContext) {
    let (cx, changes) = in_box(cx, || horizontal(0));
    let center = bounds(cx, "carousel").center();
    drag(cx, center, center - point(px(20.), px(0.)));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn vertical_next_button_sits_below_the_carousel(cx: &mut TestAppContext) {
    let (cx, changes) = in_box(cx, || vertical(0));
    let carousel = bounds(cx, "carousel");
    click_at(cx, point(carousel.center().x, carousel.bottom() + px(34.)));
    assert_eq!(*changes.borrow(), vec![1]);
}
