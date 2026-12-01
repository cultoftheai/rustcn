//! Window tests of `Toaster`.

use std::time::Duration;

use gpui::{
    AnyElement, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{Button, Toast, ToastId, Toaster};

use crate::support::{Log, open_window, rerender};

/// A window with only a toaster.
fn toaster(cx: &mut TestAppContext) -> &mut VisualTestContext {
    open_window(cx, |_, _| Toaster::new().into_any_element())
}

/// Adds `toast` and draws it at its place: the first frame measures it, the second draws it.
fn add(cx: &mut VisualTestContext, toast: Toast) -> ToastId {
    let id = cx.update(|_, cx| Toaster::add(toast, cx));
    rerender(cx);
    rerender(cx);
    id
}

fn toasts(cx: &mut VisualTestContext) -> Vec<ToastId> {
    cx.update(|_, cx| Toaster::toasts(cx))
}

fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

/// The size of the window, at least as wide as the `sm` breakpoint.
fn viewport(cx: &mut VisualTestContext) -> gpui::Size<Pixels> {
    let size = cx.update(|window, _| window.viewport_size());
    assert!(size.width >= px(640.), "{size:?}");
    size
}

/// The vertical center of a 62px front toast: one title line and 28px buttons.
fn toast_center_y(cx: &mut VisualTestContext) -> Pixels {
    viewport(cx).height - px(16.) - px(31.)
}

/// The center of the close button of the front toast.
fn close_center(cx: &mut VisualTestContext) -> Point<Pixels> {
    let x = viewport(cx).width - px(47.);
    point(x, toast_center_y(cx))
}

/// A point 4px inside the right edge of the action button of the front toast.
fn action_point(cx: &mut VisualTestContext) -> Point<Pixels> {
    let x = viewport(cx).width - px(77.);
    point(x, toast_center_y(cx))
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
    rerender(cx);
}

fn move_to(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_mouse_move(position, None, Modifiers::none());
    rerender(cx);
}

#[gpui::test]
fn added_toast_is_listed_newest_first(cx: &mut TestAppContext) {
    let cx = toaster(cx);
    let first = add(cx, Toast::new().title("First"));
    let second = add(cx, Toast::new().title("Second"));
    assert_eq!(toasts(cx), vec![second, first]);
}

#[gpui::test]
fn toast_closes_after_five_seconds(cx: &mut TestAppContext) {
    let cx = toaster(cx);
    let id = add(cx, Toast::new().title("Event created"));
    wait(cx, 4999);
    assert_eq!(toasts(cx), vec![id]);
    wait(cx, 1);
    assert!(toasts(cx).is_empty());
}

#[gpui::test]
fn close_button_closes_toast(cx: &mut TestAppContext) {
    let cx = toaster(cx);
    add(cx, Toast::new().title("Event created"));
    let close = close_center(cx);
    click_at(cx, close);
    assert!(toasts(cx).is_empty());
}

#[gpui::test]
fn action_calls_handler_with_toast_id(cx: &mut TestAppContext) {
    let cx = toaster(cx);
    let clicked: Log<ToastId> = Log::default();
    let log = clicked.clone();
    let id = add(
        cx,
        Toast::new()
            .title("Event created")
            .action("Undo", move |id, _, _| log.borrow_mut().push(id)),
    );
    let action = action_point(cx);
    click_at(cx, action);
    assert_eq!(*clicked.borrow(), vec![id]);
    assert_eq!(toasts(cx), vec![id]);
}

#[gpui::test]
fn hovering_stack_pauses_timers(cx: &mut TestAppContext) {
    let cx = toaster(cx);
    let id = add(cx, Toast::new().title("Event created"));
    wait(cx, 1000);
    let center = point(viewport(cx).width - px(208.), toast_center_y(cx));
    move_to(cx, center);
    wait(cx, 10_000);
    assert_eq!(toasts(cx), vec![id]);
    move_to(cx, point(px(1.), px(1.)));
    wait(cx, 3999);
    assert_eq!(toasts(cx), vec![id]);
    wait(cx, 1);
    assert!(toasts(cx).is_empty());
}

#[gpui::test]
fn toast_blocks_clicks_to_the_page(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let log = below.clone();
    let cx = open_window(cx, move |_, _| page_under_toaster(&log));
    add(cx, Toast::new().title("Event created"));
    let title = point(viewport(cx).width - px(300.), toast_center_y(cx));
    click_at(cx, title);
    assert!(below.borrow().is_empty());
}

/// A full-window button that logs its clicks, under a toaster.
fn page_under_toaster(log: &Log<()>) -> AnyElement {
    let log = log.clone();
    div()
        .size_full()
        .relative()
        .child(
            Button::new()
                .absolute()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(())),
        )
        .child(Toaster::new())
        .into_any_element()
}
