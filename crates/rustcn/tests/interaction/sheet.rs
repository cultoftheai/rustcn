//! Window tests of `Sheet`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    FocusHandle, Modifiers, Pixels, Point, Size, TestAppContext, VisualTestContext, canvas, div,
    point, prelude::*, px,
};
use rustcn::{Button, Sheet, SheetFooter, SheetSide};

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

/// The width of a left or right panel: 3/4 of the viewport, at most 384px from 640px.
fn side_width(viewport_width: Pixels) -> Pixels {
    let width = viewport_width * 0.75;
    if viewport_width >= px(640.) {
        width.min(px(384.))
    } else {
        width
    }
}

/// Lets the slide of the panel end, so the panel sits at its edge.
fn settle(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    rerender(cx);
}

/// The center of the 28px close button, 12px from the top right corner of a right sheet.
fn close_button_center(cx: &mut VisualTestContext) -> Point<Pixels> {
    let viewport = viewport(cx);
    point(viewport.width - px(12.) - px(14.), px(12.) + px(14.))
}

#[gpui::test]
fn closed_sheet_renders_nothing(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(false)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_none());
}

#[gpui::test]
fn open_sheet_renders_its_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_some());
}

#[gpui::test]
fn sheet_backdrop_blocks_clicks_below(cx: &mut TestAppContext) {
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
            .child(Sheet::new().open(true).title("Title"))
            .into_any_element()
    });
    click(cx, "below");
    assert!(below.borrow().is_empty());
}

#[gpui::test]
fn clicking_backdrop_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Sheet::new()
            .open(true)
            .title("Title")
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn clicking_panel_does_not_call_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Sheet::new()
            .open(true)
            .title("Title")
            .child(target("body", "Body"))
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    click(cx, "body");
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn escape_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Sheet::new()
            .open(true)
            .title("Title")
            .on_close(move |_, _| log.borrow_mut().push(()))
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
                Sheet::new()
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
fn closing_sheet_fades_out_then_disappears(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let closes: Log<()> = Log::default();
    let painted = Rc::new(Cell::new(false));
    let (open_flag, log, probe) = (open.clone(), closes.clone(), painted.clone());
    let cx = open_window(cx, move |_, _| {
        let (log, probe) = (log.clone(), probe.clone());
        Sheet::new()
            .open(open_flag.get())
            .title(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true)))
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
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
fn right_sheet_fills_the_right_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let body = bounds(cx, "body");
    assert_eq!(body.right(), viewport.width);
    assert_eq!(body.size.width, side_width(viewport.width) - px(1.));
    assert_eq!(bounds(cx, "title").origin.y, px(16.));
}

#[gpui::test]
fn left_sheet_fills_the_left_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .side(SheetSide::Left)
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
fn top_sheet_spans_the_top_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .side(SheetSide::Top)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let body = bounds(cx, "body");
    assert_eq!(body.size.width, viewport.width);
    assert_eq!(body.left(), px(0.));
    assert_eq!(bounds(cx, "title").origin.y, px(16.));
}

#[gpui::test]
fn bottom_sheet_spans_the_bottom_edge(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .side(SheetSide::Bottom)
            .show_close_button(false)
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let viewport = viewport(cx);
    let body = bounds(cx, "body");
    assert_eq!(body.size.width, viewport.width);
    assert_eq!(body.bottom(), viewport.height);
}

#[gpui::test]
fn title_is_one_24px_line(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new().open(true).title(title()).into_any_element()
    });
    settle(cx);
    assert_eq!(bounds(cx, "title").size.height, px(24.));
}

#[gpui::test]
fn description_is_2px_below_the_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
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
fn body_is_16px_below_the_header(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .title(title())
            .child(body())
            .into_any_element()
    });
    settle(cx);
    let (title, body) = (bounds(cx, "title"), bounds(cx, "body"));
    assert_eq!(body.origin.y, title.bottom() + px(16.) + px(16.));
    assert_eq!(body.origin.x, title.origin.x - px(16.));
}

#[gpui::test]
fn footer_sits_at_the_bottom_of_a_side_sheet(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .title("Title")
            .footer(
                SheetFooter::new().child(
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
    let closes: Log<()> = Log::default();
    let (action_log, close_log) = (actions.clone(), closes.clone());
    let cx = open_window(cx, move |_, _| {
        let (action_log, close_log) = (action_log.clone(), close_log.clone());
        Sheet::new()
            .open(true)
            .title("Title")
            .footer(
                SheetFooter::new().child(target(
                    "action",
                    Button::new()
                        .size_full()
                        .on_click(move |_, _, _| action_log.borrow_mut().push(())),
                )),
            )
            .on_close(move |_, _| close_log.borrow_mut().push(()))
            .into_any_element()
    });
    settle(cx);
    click(cx, "action");
    assert_eq!(actions.borrow().len(), 1);
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn close_button_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Sheet::new()
            .open(true)
            .title(title())
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    settle(cx);
    let center = close_button_center(cx);
    cx.simulate_click(center, Modifiers::none());
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn hidden_close_button_does_not_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Sheet::new()
            .open(true)
            .show_close_button(false)
            .title(title())
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    settle(cx);
    let center = close_button_center(cx);
    cx.simulate_click(center, Modifiers::none());
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn max_height_style_limits_a_top_sheet(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Sheet::new()
            .open(true)
            .side(SheetSide::Top)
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
fn sheet_traps_focus_while_open(cx: &mut TestAppContext) {
    assert_modal_traps_focus(
        cx,
        Box::new(|open, first, second| {
            Sheet::new()
                .open(open)
                .title("Title")
                .show_close_button(false)
                .child(first)
                .child(second)
                .on_close(|_, _| {})
                .into_any_element()
        }),
    );
}
