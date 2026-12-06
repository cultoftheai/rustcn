//! Window tests of `Drawer`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    FocusHandle, Modifiers, MouseButton, Pixels, Point, Size, TestAppContext, VisualTestContext,
    canvas, div, point, prelude::*, px,
};
use rustcn::{Button, Drawer, DrawerFooter, DrawerSnapPoint, DrawerSwipeDirection};

use crate::modal_focus::assert_modal_traps_focus;
use crate::support::{Log, click, open_window, rerender, target};

fn title() -> impl IntoElement {
    div().debug_selector(|| "title".into()).child("Title")
}

fn body() -> impl IntoElement {
    div().w_full().h(px(10.)).debug_selector(|| "body".into())
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not rendered"))
}

fn viewport(cx: &mut VisualTestContext) -> Size<Pixels> {
    cx.update(|window, _| window.viewport_size())
}

/// The width of a left or right panel: 384px from a 640px viewport, else 3/4 of it.
fn side_width(viewport_width: Pixels) -> Pixels {
    if viewport_width >= px(640.) {
        px(384.)
    } else {
        viewport_width * 0.75
    }
}

/// How far a panel `panel_height` high is moved down to show only `visible` above the edge.
fn snap_offset(visible: Pixels, panel_height: Pixels) -> Pixels {
    panel_height - visible.min(panel_height)
}

/// Lets the slide of the panel end, so the panel sits at its edge.
fn settle(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    rerender(cx);
}

/// Presses at `from`, moves past the drag threshold, moves to `to` and releases there.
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

fn closing_log() -> (
    Log<()>,
    impl Fn(&mut gpui::Window, &mut gpui::App) + Clone + 'static,
) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    (closes, move |_: &mut gpui::Window, _: &mut gpui::App| {
        log.borrow_mut().push(())
    })
}

#[gpui::test]
fn closed_drawer_renders_nothing(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(false)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_none());
}

#[gpui::test]
fn open_drawer_renders_its_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_some());
}

#[gpui::test]
fn drawer_backdrop_blocks_clicks_below(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let log = below.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .child(target(
                "below",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(())),
            ))
            .child(Drawer::new().open(true).title("Title"))
            .into_any_element()
    });
    settle(cx);
    click(cx, "below");
    assert!(below.borrow().is_empty());
}

#[gpui::test]
fn clicking_backdrop_calls_on_close(cx: &mut TestAppContext) {
    let (closes, on_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        Drawer::new()
            .open(true)
            .title("Title")
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn clicking_panel_does_not_call_on_close(cx: &mut TestAppContext) {
    let (closes, on_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        Drawer::new()
            .open(true)
            .title("Title")
            .child(target("body", "Body"))
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    click(cx, "body");
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn escape_calls_on_close(cx: &mut TestAppContext) {
    let (closes, on_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        Drawer::new()
            .open(true)
            .title("Title")
            .on_close(on_close.clone())
            .into_any_element()
    });
    cx.simulate_keystrokes("escape");
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn closing_restores_previous_focus(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(false));
    let page: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let (open_flag, page_slot) = (open.clone(), page.clone());
    let cx = open_window(cx, move |_, cx| {
        let handle = page_slot
            .borrow_mut()
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        div()
            .track_focus(&handle)
            .child(
                Drawer::new()
                    .open(open_flag.get())
                    .title("Title")
                    .on_close(|_, _| {}),
            )
            .into_any_element()
    });
    let handle = page.borrow().clone().expect("page focus handle");
    cx.update(|window, _| window.focus(&handle));
    cx.run_until_parked();
    assert!(cx.update(|window, _| handle.is_focused(window)));

    open.set(true);
    rerender(cx);
    assert!(!cx.update(|window, _| handle.is_focused(window)));

    open.set(false);
    rerender(cx);
    assert!(cx.update(|window, _| handle.is_focused(window)));
}

#[gpui::test]
fn closing_drawer_slides_out_then_disappears(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let (closes, on_close) = closing_log();
    let painted = Rc::new(Cell::new(false));
    let (open_flag, probe) = (open.clone(), painted.clone());
    let cx = open_window(cx, move |_, _| {
        let probe = probe.clone();
        Drawer::new()
            .open(open_flag.get())
            .title(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true)))
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    open.set(false);
    rerender(cx);
    assert!(painted.get());

    cx.simulate_keystrokes("escape");
    assert!(closes.borrow().is_empty());

    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    painted.set(false);
    rerender(cx);
    assert!(!painted.get());
}

#[gpui::test]
fn bottom_drawer_spans_the_bottom_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let body = bounds(cx, "body");
    assert_eq!(body.bottom(), viewport.height);
    assert_eq!(body.size.width, viewport.width);
    assert_eq!(
        bounds(cx, "title").origin.y,
        viewport.height - px(51.) + px(1.) + px(16.)
    );
}

#[gpui::test]
fn vertical_drawer_stops_96px_below_the_top(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .title(title())
            .child(div().flex_none().h(px(2000.)))
            .into_any_element()
    });
    settle(cx);
    assert_eq!(bounds(cx, "title").origin.y, px(96.) + px(1.) + px(16.));
}

#[gpui::test]
fn top_drawer_spans_the_top_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Up)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    assert_eq!(bounds(cx, "body").size.width, viewport.width);
    assert_eq!(bounds(cx, "title").origin.y, px(16.));
}

#[gpui::test]
fn left_drawer_fills_the_left_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Left)
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let body = bounds(cx, "body");
    assert_eq!(body.left(), px(0.));
    assert_eq!(body.size.width, side_width(viewport.width) - px(1.));
}

#[gpui::test]
fn right_drawer_fills_the_right_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Right)
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let body = bounds(cx, "body");
    assert_eq!(body.right(), viewport.width);
    assert_eq!(body.size.width, side_width(viewport.width) - px(1.));
}

#[gpui::test]
fn title_is_one_24px_line(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new().open(true).title(title()).into_any_element()
    });
    settle(cx);
    assert_eq!(bounds(cx, "title").size.height, px(24.));
}

#[gpui::test]
fn description_is_2px_below_the_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .title(title())
            .description(div().debug_selector(|| "description".into()).child("Text"))
            .into_any_element()
    });
    settle(cx);
    let (title, description) = (bounds(cx, "title"), bounds(cx, "description"));
    assert_eq!(description.origin.y, title.bottom() + px(2.));
}

#[gpui::test]
fn body_starts_below_the_header(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Right)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let (title, body) = (bounds(cx, "title"), bounds(cx, "body"));
    assert_eq!(body.origin.y, title.bottom());
    assert_eq!(body.origin.x, title.origin.x - px(16.));
}

#[gpui::test]
fn footer_sits_at_the_bottom_of_a_side_drawer(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Right)
            .title("Title")
            .footer(
                DrawerFooter::new().child(
                    div()
                        .w_full()
                        .h(px(10.))
                        .debug_selector(|| "footer-child".into()),
                ),
            )
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let child = bounds(cx, "footer-child");
    assert_eq!(child.bottom(), viewport.height - px(16.));
    assert_eq!(
        child.size.width,
        side_width(viewport.width) - px(1.) - px(32.)
    );
}

#[gpui::test]
fn footer_child_receives_clicks(cx: &mut TestAppContext) {
    let actions: Log<()> = Log::default();
    let (closes, on_close) = closing_log();
    let action_log = actions.clone();
    let cx = open_window(cx, move |_, _| {
        let action_log = action_log.clone();
        Drawer::new()
            .open(true)
            .title("Title")
            .footer(
                DrawerFooter::new().child(target(
                    "action",
                    Button::new()
                        .size_full()
                        .on_click(move |_, _, _| action_log.borrow_mut().push(())),
                )),
            )
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    click(cx, "action");
    assert_eq!(actions.borrow().len(), 1);
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn swipe_handle_adds_12px_above_the_header(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .show_swipe_handle(true)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    assert_eq!(
        bounds(cx, "title").origin.y,
        viewport.height - px(63.) + px(29.)
    );
}

#[gpui::test]
fn dragging_down_past_half_calls_on_close(cx: &mut TestAppContext) {
    let (closes, on_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        Drawer::new()
            .open(true)
            .title(title())
            .child(body())
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    let start = bounds(cx, "title").center();
    drag(cx, start, start + point(px(0.), px(40.)));
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn short_drag_puts_the_panel_back(cx: &mut TestAppContext) {
    let (closes, on_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        Drawer::new()
            .open(true)
            .title(title())
            .child(body())
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    let start = bounds(cx, "title").center();
    drag(cx, start, start + point(px(0.), px(10.)));
    rerender(cx);
    let viewport = viewport(cx);
    assert!(closes.borrow().is_empty());
    assert_eq!(bounds(cx, "body").bottom(), viewport.height);
}

#[gpui::test]
fn non_modal_drawer_lets_clicks_reach_the_page(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let log = below.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .child(target(
                "below",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(())),
            ))
            .child(Drawer::new().open(true).modal(false).title("Title"))
            .into_any_element()
    });
    settle(cx);
    click(cx, "below");
    assert_eq!(below.borrow().len(), 1);
}

#[gpui::test]
fn clicking_outside_a_non_modal_drawer_calls_on_close(cx: &mut TestAppContext) {
    let (closes, on_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        Drawer::new()
            .open(true)
            .modal(false)
            .title("Title")
            .on_close(on_close.clone())
            .into_any_element()
    });
    settle(cx);
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn disabled_pointer_dismissal_ignores_outside_presses(cx: &mut TestAppContext) {
    for modal in [true, false] {
        let (closes, on_close) = closing_log();
        let cx = open_window(cx, move |_, _| {
            Drawer::new()
                .open(true)
                .modal(modal)
                .disable_pointer_dismissal(true)
                .title("Title")
                .on_close(on_close.clone())
                .into_any_element()
        });
        settle(cx);
        cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
        assert!(closes.borrow().is_empty(), "modal: {modal}");
        cx.simulate_keystrokes("escape");
        assert_eq!(closes.borrow().len(), 1, "modal: {modal}");
    }
}

fn snap_drawer() -> Drawer {
    Drawer::new()
        .open(true)
        .snap_points([
            DrawerSnapPoint::Height(px(496.)),
            DrawerSnapPoint::Fraction(1.),
        ])
        .title(title())
        .child(body())
}

#[gpui::test]
fn drawer_opens_at_its_first_snap_point(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| snap_drawer().into_any_element());
    settle(cx);
    let viewport = viewport(cx);
    let offset = snap_offset(px(496.), viewport.height - px(96.));
    assert_eq!(
        bounds(cx, "title").origin.y,
        px(96.) + offset + px(1.) + px(16.)
    );
}

#[gpui::test]
fn dragging_up_expands_to_the_full_snap_point(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| snap_drawer().into_any_element());
    settle(cx);
    let viewport = viewport(cx);
    let offset = snap_offset(px(496.), viewport.height - px(96.));
    let start = bounds(cx, "title").center();
    drag(cx, start, start - point(px(0.), offset));
    rerender(cx);
    assert_eq!(bounds(cx, "title").origin.y, px(96.) + px(1.) + px(16.));
}

#[gpui::test]
fn escape_closes_only_the_frontmost_drawer(cx: &mut TestAppContext) {
    let (back, on_back_close) = closing_log();
    let (front, on_front_close) = closing_log();
    let cx = open_window(cx, move |_, _| {
        div()
            .child(
                Drawer::new()
                    .id("back")
                    .open(true)
                    .title("Back")
                    .on_close(on_back_close.clone()),
            )
            .child(
                Drawer::new()
                    .id("front")
                    .open(true)
                    .title("Front")
                    .on_close(on_front_close.clone()),
            )
            .into_any_element()
    });
    settle(cx);
    cx.simulate_keystrokes("escape");
    assert!(back.borrow().is_empty());
    assert_eq!(front.borrow().len(), 1);
}

#[gpui::test]
fn max_height_style_limits_a_drawer(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Up)
            .max_h(px(100.))
            .child(
                div()
                    .debug_selector(|| "content".into())
                    .min_h_0()
                    .overflow_hidden()
                    .child(div().h(px(500.))),
            )
            .into_any_element()
    });
    settle(cx);
    assert!(bounds(cx, "content").bottom() <= px(100.));
}

#[gpui::test]
fn width_style_overrides_the_side_width(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Drawer::new()
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Right)
            .w(px(200.))
            .child(body())
            .into_any_element()
    });
    settle(cx);
    assert_eq!(bounds(cx, "body").size.width, px(199.));
}

#[gpui::test]
fn drawer_traps_focus_while_open(cx: &mut TestAppContext) {
    assert_modal_traps_focus(
        cx,
        Box::new(|open, first, second| {
            Drawer::new()
                .open(open)
                .title("Title")
                .child(first)
                .child(second)
                .on_close(|_, _| {})
                .into_any_element()
        }),
    );
}
