//! Window tests of `AlertDialog`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{FocusHandle, Focusable, StyledText, TestAppContext, canvas, div, prelude::*, px, size};
use rustcn::{AlertDialog, AlertDialogMedia, AlertDialogSize, Button, Input, InputState};

use crate::modal_focus::assert_modal_traps_focus;
use crate::support::{Log, click, open_window, rerender, target};

#[gpui::test]
fn closed_alert_dialog_renders_nothing(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        AlertDialog::new()
            .open(false)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_none());
}

#[gpui::test]
fn open_alert_dialog_renders_its_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        AlertDialog::new()
            .open(true)
            .title(target("title", "Title"))
            .into_any_element()
    });
    assert!(cx.debug_bounds("title").is_some());
}

#[gpui::test]
fn alert_dialog_backdrop_blocks_clicks_and_stays_open(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let closes: Log<()> = Log::default();
    let (below_log, close_log) = (below.clone(), closes.clone());
    let cx = open_window(cx, move |_, _| {
        let (below_log, close_log) = (below_log.clone(), close_log.clone());
        div()
            .child(target(
                "below",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| below_log.borrow_mut().push(())),
            ))
            .child(
                AlertDialog::new()
                    .open(true)
                    .title("Title")
                    .description(target("body", "Body"))
                    .on_close(move |_, _| close_log.borrow_mut().push(())),
            )
            .into_any_element()
    });
    click(cx, "body");
    assert!(closes.borrow().is_empty());
    click(cx, "below");
    assert!(below.borrow().is_empty());
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn alert_dialog_cancel_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        AlertDialog::new()
            .open(true)
            .title("Title")
            .cancel(target("cancel", "Cancel"))
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    click(cx, "cancel");
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn alert_dialog_action_receives_clicks(cx: &mut TestAppContext) {
    let actions: Log<()> = Log::default();
    let closes: Log<()> = Log::default();
    let (action_log, close_log) = (actions.clone(), closes.clone());
    let cx = open_window(cx, move |_, _| {
        let (action_log, close_log) = (action_log.clone(), close_log.clone());
        AlertDialog::new()
            .open(true)
            .title("Title")
            .action(target(
                "action",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| action_log.borrow_mut().push(())),
            ))
            .on_close(move |_, _| close_log.borrow_mut().push(()))
            .into_any_element()
    });
    click(cx, "action");
    assert_eq!(actions.borrow().len(), 1);
    assert!(closes.borrow().is_empty());
}

#[gpui::test]
fn escape_calls_on_close(cx: &mut TestAppContext) {
    let closes: Log<()> = Log::default();
    let log = closes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        AlertDialog::new()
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
                AlertDialog::new()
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
        AlertDialog::new()
            .open(open_flag.get())
            .title(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true)))
            .cancel(target("cancel", "Cancel"))
            .on_close(move |_, _| log.borrow_mut().push(()))
            .into_any_element()
    });
    open.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(painted.get());

    click(cx, "cancel");
    assert!(closes.borrow().is_empty());

    painted.set(false);
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(!painted.get());
}

#[gpui::test]
fn media_is_a_40px_square(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .child(
                AlertDialogMedia::new().child(div().size_full().debug_selector(|| "media".into())),
            )
            .into_any_element()
    });
    let bounds = cx.debug_bounds("media").expect("media was not rendered");
    assert_eq!(bounds.size, size(px(40.), px(40.)));
}

#[gpui::test]
fn default_header_puts_media_left_of_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        AlertDialog::new()
            .open(true)
            .media(
                AlertDialogMedia::new().child(div().size_full().debug_selector(|| "media".into())),
            )
            .title(target("title", "Title"))
            .into_any_element()
    });
    let media = cx.debug_bounds("media").expect("media was not rendered");
    let title = cx.debug_bounds("title").expect("title was not rendered");
    assert_eq!(title.origin.x, media.origin.x + media.size.width + px(16.));
    assert_eq!(title.origin.y, media.origin.y);
}

#[gpui::test]
fn small_alert_dialog_footer_splits_two_columns(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        AlertDialog::new()
            .open(true)
            .size(AlertDialogSize::Small)
            .title("Title")
            .cancel("Cancel")
            .action(div().debug_selector(|| "action".into()).child("Allow"))
            .into_any_element()
    });
    let action = cx.debug_bounds("action").expect("action was not rendered");
    assert_eq!(action.size.width, px(140.));
}

const LONG_DESCRIPTION: &str = "This action cannot be undone. This will permanently delete your \
    account from our servers. Your projects, settings and billing history are removed too. \
    Shared links stop working at once. Export anything you want to keep before you continue.";

type LayoutSlot = Rc<RefCell<Option<gpui::TextLayout>>>;

/// A new `StyledText` of the long description, whose layout `slot` keeps.
fn long_text(slot: &LayoutSlot) -> StyledText {
    let text = StyledText::new(LONG_DESCRIPTION);
    slot.replace(Some(text.layout().clone()));
    text
}

fn line_count(slot: &LayoutSlot) -> usize {
    let layout = slot.borrow().clone().expect("text was rendered");
    layout.wrapped_text().lines().count()
}

/// The lines the long description breaks into in a box of `width`.
fn reference_lines(cx: &mut TestAppContext, width: gpui::Pixels) -> usize {
    let slot = LayoutSlot::default();
    let text = slot.clone();
    open_window(cx, move |_, _| {
        div()
            .w(width)
            .text_sm()
            .child(long_text(&text))
            .into_any_element()
    });
    line_count(&slot)
}

/// The lines and width of the description of an open dialog of `size`.
fn description_lines(cx: &mut TestAppContext, size: AlertDialogSize) -> (usize, gpui::Pixels) {
    let slot = LayoutSlot::default();
    let text = slot.clone();
    open_window(cx, move |_, _| {
        AlertDialog::new()
            .open(true)
            .size(size)
            .media(AlertDialogMedia::new())
            .title("Title")
            .description(long_text(&text))
            .into_any_element()
    });
    let width = slot
        .borrow()
        .clone()
        .expect("text was rendered")
        .bounds()
        .size
        .width;
    (line_count(&slot), width)
}

#[gpui::test]
fn description_wraps_inside_a_default_dialog(cx: &mut TestAppContext) {
    let (lines, width) = description_lines(cx, AlertDialogSize::Default);
    let text_column = px(384.) - px(32.) - px(40.) - px(16.);
    assert!(
        width <= text_column,
        "{width:?} is wider than {text_column:?}"
    );
    assert_eq!(lines, reference_lines(cx, width));
}

#[gpui::test]
fn description_wraps_inside_a_small_dialog(cx: &mut TestAppContext) {
    let (lines, width) = description_lines(cx, AlertDialogSize::Small);
    let text_column = px(320.) - px(32.);
    assert!(
        width <= text_column,
        "{width:?} is wider than {text_column:?}"
    );
    assert_eq!(lines, reference_lines(cx, width));
}

#[gpui::test]
fn alert_dialog_traps_focus_while_open(cx: &mut TestAppContext) {
    assert_modal_traps_focus(
        cx,
        Box::new(|open, first, second| {
            AlertDialog::new()
                .open(open)
                .title("Title")
                .description(first)
                .action(second)
                .on_close(|_, _| {})
                .into_any_element()
        }),
    );
}

#[gpui::test]
fn tab_cycles_between_the_buttons_without_leaving(cx: &mut TestAppContext) {
    let page = cx.new(InputState::new);
    let clicks: Log<&str> = Log::default();
    let open = Rc::new(Cell::new(false));
    let (flag, log, state) = (open.clone(), clicks.clone(), page.clone());
    let cx = open_window(cx, move |_, _| {
        let (cancel_log, action_log) = (log.clone(), log.clone());
        div()
            .child(Input::new().state(&state))
            .child(
                AlertDialog::new()
                    .open(flag.get())
                    .title("Title")
                    .cancel("Cancel")
                    .action(
                        Button::new()
                            .on_click(move |_, _, _| action_log.borrow_mut().push("action"))
                            .child("Continue"),
                    )
                    .on_close(move |_, _| cancel_log.borrow_mut().push("cancel")),
            )
            .into_any_element()
    });
    cx.update(|window, cx| window.focus(&page.read(cx).focus_handle(cx)));
    open.set(true);
    rerender(cx);

    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("tab enter");
    cx.simulate_keystrokes("tab tab enter");
    cx.simulate_keystrokes("shift-tab enter");
    assert_eq!(*clicks.borrow(), ["cancel", "action", "action", "cancel"]);
    assert!(!cx.update(|window, cx| page.read(cx).focus_handle(cx).is_focused(window)));
}
