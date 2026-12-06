//! Window tests of `Dialog`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    FocusHandle, Modifiers, TestAppContext, VisualTestContext, canvas, div, point, prelude::*, px,
};
use rustcn::{Button, Dialog, DialogFooter};

use crate::modal_focus::assert_modal_traps_focus;
use crate::support::{Log, click, open_window, target};

fn title() -> impl IntoElement {
    div().debug_selector(|| "title".into()).child("Title")
}

fn body() -> impl IntoElement {
    div().w_full().h(px(10.)).debug_selector(|| "body".into())
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not rendered"))
}

#[gpui::test]
fn closed_dialog_renders_nothing(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new()
            .open(false)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_none());
}

#[gpui::test]
fn open_dialog_renders_its_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new()
            .open(true)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_some());
}

#[gpui::test]
fn dialog_backdrop_blocks_clicks_below(cx: &mut TestAppContext) {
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
            .child(Dialog::new().open(true).title("Title"))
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
        Dialog::new()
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
        Dialog::new()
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
        Dialog::new()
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
                Dialog::new()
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
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(!cx.update(|window, _| handle.is_focused(window)));

    open.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(cx.update(|window, _| handle.is_focused(window)));
}

#[gpui::test]
fn closing_dialog_fades_out_then_disappears(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let closes: Log<()> = Log::default();
    let painted = Rc::new(Cell::new(false));
    let (open_flag, log, probe) = (open.clone(), closes.clone(), painted.clone());
    let cx = open_window(cx, move |_, _| {
        let (log, probe) = (log.clone(), probe.clone());
        Dialog::new()
            .open(open_flag.get())
            .title(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true)))
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    open.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(painted.get());

    cx.simulate_keystrokes("escape");
    assert!(closes.borrow().is_empty());

    painted.set(false);
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(!painted.get());
}

#[gpui::test]
fn body_is_16px_below_the_header(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new()
            .open(true)
            .title(title())
            .child(body())
            .into_any_element()
    });
    let (title, body) = (bounds(cx, "title"), bounds(cx, "body"));
    assert_eq!(body.origin.y, title.origin.y + title.size.height + px(16.));
    assert_eq!(body.origin.x, title.origin.x);
}

#[gpui::test]
fn width_style_replaces_panel_width(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new()
            .open(true)
            .w(px(448.))
            .child(body())
            .into_any_element()
    });
    assert_eq!(bounds(cx, "body").size.width, px(416.));
}

#[gpui::test]
fn title_is_one_16px_line(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new().open(true).title(title()).into_any_element()
    });
    assert_eq!(bounds(cx, "title").size.height, px(16.));
}

#[gpui::test]
fn description_is_8px_below_the_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new()
            .open(true)
            .title(title())
            .description(div().debug_selector(|| "description".into()).child("Text"))
            .into_any_element()
    });
    let (title, description) = (bounds(cx, "title"), bounds(cx, "description"));
    assert_eq!(description.origin.y, title.origin.y + px(16.) + px(8.));
}

/// Clicks the center of the 28px close button, 8px from the top right corner of the panel.
fn click_close_button(cx: &mut VisualTestContext) {
    let (title, body) = (bounds(cx, "title"), bounds(cx, "body"));
    let corner = point(body.right() + px(16.), title.top() - px(16.));
    let center = point(corner.x - px(8.) - px(14.), corner.y + px(8.) + px(14.));
    cx.simulate_click(center, Modifiers::none());
}

#[gpui::test]
fn close_button_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Dialog::new()
            .open(true)
            .title(title())
            .child(body())
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    click_close_button(cx);
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn hidden_close_button_does_not_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Dialog::new()
            .open(true)
            .show_close_button(false)
            .title(title())
            .child(body())
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    click_close_button(cx);
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn footer_spans_the_panel_width(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Dialog::new()
            .open(true)
            .title("Title")
            .footer(
                DialogFooter::new().child(
                    div()
                        .w_full()
                        .h(px(10.))
                        .debug_selector(|| "footer-child".into()),
                ),
            )
            .into_any_element()
    });
    assert_eq!(bounds(cx, "footer-child").size.width, px(352.));
}

#[gpui::test]
fn footer_close_button_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Dialog::new()
            .open(true)
            .show_close_button(false)
            .child(body())
            .footer(DialogFooter::new().show_close_button(true))
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    let body = bounds(cx, "body");
    let button = point(
        body.right() - px(10.),
        body.bottom() + px(16.) + px(16.) + px(16.),
    );
    cx.simulate_click(button, Modifiers::none());
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn footer_child_receives_clicks(cx: &mut TestAppContext) {
    let actions: Log<()> = Log::default();
    let closes: Log<()> = Log::default();
    let (action_log, close_log) = (actions.clone(), closes.clone());
    let cx = open_window(cx, move |_, _| {
        let (action_log, close_log) = (action_log.clone(), close_log.clone());
        Dialog::new()
            .open(true)
            .title("Title")
            .footer(
                DialogFooter::new().child(target(
                    "action",
                    Button::new()
                        .size_full()
                        .on_click(move |_, _, _| action_log.borrow_mut().push(())),
                )),
            )
            .on_close(move |_, _| close_log.borrow_mut().push(()))
            .into_any_element()
    });
    click(cx, "action");
    assert_eq!(actions.borrow().len(), 1);
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn dialog_traps_focus_while_open(cx: &mut TestAppContext) {
    assert_modal_traps_focus(
        cx,
        Box::new(|open, first, second| {
            Dialog::new()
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
