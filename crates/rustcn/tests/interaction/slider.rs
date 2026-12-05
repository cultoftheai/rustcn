//! Window tests of `Slider`.

use gpui::{
    Bounds, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{Slider, SliderOrientation};

use crate::support::{Log, measure, open_window};

fn in_box(
    cx: &mut TestAppContext,
    slider: impl Fn() -> Slider + 'static,
) -> (&mut VisualTestContext, Log<Vec<f32>>) {
    let values: Log<Vec<f32>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .p(px(20.))
            .child(
                div()
                    .debug_selector(|| "slider".into())
                    .w(px(400.))
                    .child(slider().on_change(move |value, _, _| log.borrow_mut().push(value))),
            )
            .into_any_element()
    });
    (cx, values)
}

fn bounds(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.debug_bounds("slider").expect("element was not rendered")
}

fn press(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
}

fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: &[Point<Pixels>]) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    let nudge = from + point(px(5.), px(0.));
    cx.simulate_mouse_move(nudge, Some(MouseButton::Left), Modifiers::none());
    for position in to {
        cx.simulate_mouse_move(*position, Some(MouseButton::Left), Modifiers::none());
    }
    let last = to.last().copied().unwrap_or(nudge);
    cx.simulate_mouse_up(last, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn horizontal_slider_fills_its_width_and_is_4px_high(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "slider".into())
            .w(px(320.))
            .child(Slider::new().value([75.]))
            .into_any_element()
    });
    let size = bounds(cx).size;
    assert_eq!((size.width, size.height), (px(320.), px(4.)));
}

#[gpui::test]
fn vertical_slider_is_4px_wide_and_at_least_160px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Slider::new()
            .value([50.])
            .orientation(SliderOrientation::Vertical)
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(4.), px(160.)));
}

#[gpui::test]
fn clicking_track_reports_new_value(cx: &mut TestAppContext) {
    let (cx, values) = in_box(cx, || Slider::new().value([0.]));
    let center = bounds(cx).center();
    press(cx, center);
    assert_eq!(*values.borrow(), vec![vec![50.]]);
}

#[gpui::test]
fn press_above_the_track_on_the_thumb_band_moves_the_thumb(cx: &mut TestAppContext) {
    let (cx, values) = in_box(cx, || Slider::new().value([0.]));
    let center = bounds(cx).center();
    press(cx, center - point(px(0.), px(5.)));
    assert_eq!(*values.borrow(), vec![vec![50.]]);
}

#[gpui::test]
fn dragging_thumb_reports_values(cx: &mut TestAppContext) {
    let (cx, values) = in_box(cx, || Slider::new().value([0.]));
    let track = bounds(cx);
    let start = point(track.left() + px(6.), track.center().y);
    let past_end = point(track.right() + px(100.), track.center().y);
    drag(cx, start, &[track.center(), past_end]);
    let values = values.borrow();
    assert_eq!(values.last(), Some(&vec![100.]));
    assert!(values.contains(&vec![50.]), "{values:?}");
}

#[gpui::test]
fn clicking_moves_the_closest_thumb(cx: &mut TestAppContext) {
    let (cx, values) = in_box(cx, || Slider::new().value([10., 90.]));
    let track = bounds(cx);
    let x = track.left() + px(6. + 0.75 * 388.);
    press(cx, point(x, track.center().y));
    assert_eq!(*values.borrow(), vec![vec![10., 75.]]);
}

#[gpui::test]
fn vertical_slider_has_min_at_the_bottom(cx: &mut TestAppContext) {
    let values: Log<Vec<f32>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .p(px(20.))
            .child(
                div().debug_selector(|| "slider".into()).child(
                    Slider::new()
                        .value([0.])
                        .orientation(SliderOrientation::Vertical)
                        .h(px(200.))
                        .on_change(move |value, _, _| log.borrow_mut().push(value)),
                ),
            )
            .into_any_element()
    });
    let track = bounds(cx);
    let y = track.bottom() - px(6. + 0.25 * 188.);
    press(cx, point(track.left() + px(2.), y));
    assert_eq!(*values.borrow(), vec![vec![25.]]);
}

#[gpui::test]
fn disabled_slider_ignores_clicks(cx: &mut TestAppContext) {
    let (cx, values) = in_box(cx, || Slider::new().value([0.]).disabled(true));
    let track = bounds(cx);
    press(cx, track.center());
    drag(
        cx,
        track.center(),
        &[point(track.right(), track.center().y)],
    );
    assert!(values.borrow().is_empty());
}

fn values_after_keys(
    cx: &mut TestAppContext,
    slider: impl Fn() -> Slider + 'static,
    pressed: f32,
    keys: &str,
) -> Vec<Vec<f32>> {
    let (cx, values) = in_box(cx, slider);
    let track = bounds(cx);
    press(
        cx,
        point(track.left() + px(6. + pressed * 388.), track.center().y),
    );
    values.borrow_mut().clear();
    cx.simulate_keystrokes(keys);
    values.borrow().clone()
}

#[gpui::test]
fn keys_move_the_pressed_thumb_by_steps_and_to_the_ends(cx: &mut TestAppContext) {
    let values = values_after_keys(
        cx,
        || Slider::new().value([50.]),
        0.5,
        "right up left down pageup pagedown home end",
    );
    let expected = [51., 51., 49., 49., 60., 40., 0., 100.].map(|value| vec![value]);
    assert_eq!(values, expected);
}

#[gpui::test]
fn keys_move_the_focused_thumb_between_its_neighbours(cx: &mut TestAppContext) {
    let values = values_after_keys(
        cx,
        || Slider::new().value([20., 80.]),
        0.8,
        "home right shift-tab left end",
    );
    let expected = [
        vec![20., 20.],
        vec![20., 81.],
        vec![19., 80.],
        vec![80., 80.],
    ];
    assert_eq!(values, expected);
}

#[gpui::test]
fn disabled_slider_ignores_keys(cx: &mut TestAppContext) {
    let values = values_after_keys(
        cx,
        || Slider::new().value([50.]).disabled(true),
        0.5,
        "right",
    );
    assert!(values.is_empty());
}
