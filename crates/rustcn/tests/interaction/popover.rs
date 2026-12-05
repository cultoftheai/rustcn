//! Window tests of `Popover`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, Bounds, Div, Entity, FocusHandle, Pixels, TestAppContext, VisualTestContext, div,
    prelude::*, px,
};
use rustcn::{
    Button, Input, InputState, Popover, PopoverAlign, PopoverContent, PopoverDescription,
    PopoverHeader, PopoverSide, PopoverTitle,
};

use crate::support::{Log, click, open_window, rerender, target};

/// A `height` high box that fills the width of the panel, found by `name`.
fn probe(name: &'static str, height: f32) -> Div {
    div()
        .debug_selector(move || name.into())
        .w_full()
        .h(px(height))
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect("element was not rendered")
}

/// A popover whose trigger is the 100x40 target `trigger`, open when `open` is set. The
/// log records what it reports to `on_open_change`.
fn popover(open: bool, log: &Log<bool>, content: PopoverContent) -> Popover {
    let log = log.clone();
    Popover::new()
        .open(open)
        .on_open_change(move |open, _, _| log.borrow_mut().push(open))
        .trigger(target("trigger", "Open"))
        .child(content)
}

/// The popover placed 200px from the top and 300px from the left of the window.
fn placed(popover: Popover) -> AnyElement {
    div()
        .flex()
        .items_start()
        .pt(px(200.))
        .pl(px(300.))
        .child(popover)
        .into_any_element()
}

/// A window with a popover built from `content`, placed as by [`placed`].
fn popover_window(
    cx: &mut TestAppContext,
    open: bool,
    content: impl Fn() -> PopoverContent + 'static,
) -> (&mut VisualTestContext, Log<bool>) {
    let changes: Log<bool> = Log::default();
    let log = changes.clone();
    let cx = open_window(cx, move |_, _| placed(popover(open, &log, content())));
    rerender(cx);
    (cx, changes)
}

fn full_probe() -> PopoverContent {
    PopoverContent::new().child(probe("content", 20.))
}

#[gpui::test]
fn clicking_trigger_reports_open(cx: &mut TestAppContext) {
    let (cx, changes) = popover_window(cx, false, full_probe);
    click(cx, "trigger");
    assert_eq!(*changes.borrow(), vec![true]);
}

#[gpui::test]
fn clicking_trigger_of_open_popover_reports_close_once(cx: &mut TestAppContext) {
    let (cx, changes) = popover_window(cx, true, full_probe);
    click(cx, "trigger");
    assert_eq!(*changes.borrow(), vec![false]);
}

#[gpui::test]
fn closed_popover_renders_only_the_trigger(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, false, full_probe);
    assert!(cx.debug_bounds("trigger").is_some());
    assert!(cx.debug_bounds("content").is_none());
}

#[gpui::test]
fn open_popover_renders_its_content(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, full_probe);
    assert!(cx.debug_bounds("content").is_some());
}

#[gpui::test]
fn content_opens_4px_below_trigger_centered(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, full_probe);
    let (trigger, content) = (bounds(cx, "trigger"), bounds(cx, "content"));
    assert_eq!(content.top(), trigger.bottom() + px(4.) + px(10.));
    assert_eq!(content.center().x, trigger.center().x);
}

#[gpui::test]
fn start_aligned_content_lines_up_with_trigger(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, || full_probe().align(PopoverAlign::Start));
    let (trigger, content) = (bounds(cx, "trigger"), bounds(cx, "content"));
    assert_eq!(content.left(), trigger.left() + px(10.));
}

#[gpui::test]
fn content_is_288px_wide_with_10px_padding(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, full_probe);
    let (trigger, content) = (bounds(cx, "trigger"), bounds(cx, "content"));
    assert_eq!(content.size.width, px(268.));
    assert_eq!(content.left(), trigger.center().x - px(144.) + px(10.));
}

#[gpui::test]
fn style_attributes_style_the_content(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, || full_probe().w(px(320.)));
    assert_eq!(bounds(cx, "content").size.width, px(300.));
    assert_eq!(bounds(cx, "trigger").size.width, px(100.));
}

#[gpui::test]
fn content_children_are_10px_apart(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, || {
        PopoverContent::new()
            .child(probe("first", 20.))
            .child(probe("second", 20.))
    });
    let (first, second) = (bounds(cx, "first"), bounds(cx, "second"));
    assert_eq!(second.top(), first.bottom() + px(10.));
}

#[gpui::test]
fn content_stays_inside_window(cx: &mut TestAppContext) {
    let changes: Log<bool> = Log::default();
    let cx = open_window(cx, move |_, _| {
        div()
            .size_full()
            .flex()
            .justify_end()
            .pt(px(200.))
            .child(popover(
                true,
                &changes,
                full_probe().side(PopoverSide::Right),
            ))
            .into_any_element()
    });
    rerender(cx);
    let window = cx.update(|window, _| window.viewport_size());
    let content = bounds(cx, "content");
    assert!(
        content.right() <= window.width - px(5.) - px(10.),
        "{content:?} in {window:?}"
    );
}

#[gpui::test]
fn content_near_the_window_bottom_opens_above_the_trigger(cx: &mut TestAppContext) {
    let changes: Log<bool> = Log::default();
    let cx = open_window(cx, move |_, _| {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_end()
            .items_center()
            .pb(px(8.))
            .child(popover(true, &changes, full_probe()))
            .into_any_element()
    });
    rerender(cx);
    let trigger = bounds(cx, "trigger");
    let content = bounds(cx, "content");
    assert_eq!(content.bottom(), trigger.top() - px(4.) - px(10.));
}

#[gpui::test]
fn header_puts_description_2px_below_title(cx: &mut TestAppContext) {
    let (cx, _) = popover_window(cx, true, || {
        PopoverContent::new().child(
            PopoverHeader::new()
                .child(PopoverTitle::new().child(probe("title", 20.)))
                .child(PopoverDescription::new().child(probe("description", 20.))),
        )
    });
    let (title, description) = (bounds(cx, "title"), bounds(cx, "description"));
    assert_eq!(description.top(), title.bottom() + px(2.));
}

#[gpui::test]
fn clicking_outside_reports_close_and_reaches_the_page(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let changes: Log<bool> = Log::default();
    let (below_log, change_log) = (below.clone(), changes.clone());
    let cx = open_window(cx, move |_, _| {
        let below_log = below_log.clone();
        div()
            .flex()
            .gap_4()
            .child(popover(true, &change_log, full_probe()))
            .child(target(
                "below",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| below_log.borrow_mut().push(())),
            ))
            .into_any_element()
    });
    rerender(cx);
    click(cx, "below");
    assert_eq!(below.borrow().len(), 1);
    assert_eq!(*changes.borrow(), vec![false]);
}

#[gpui::test]
fn clicking_content_keeps_it_open_and_blocks_the_page(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let changes: Log<bool> = Log::default();
    let (below_log, change_log) = (below.clone(), changes.clone());
    let cx = open_window(cx, move |_, _| {
        let below_log = below_log.clone();
        div()
            .size_full()
            .relative()
            .child(
                Button::new()
                    .absolute()
                    .size_full()
                    .on_click(move |_, _, _| below_log.borrow_mut().push(())),
            )
            .child(div().absolute().top(px(200.)).left(px(300.)).child(popover(
                true,
                &change_log,
                full_probe(),
            )))
            .into_any_element()
    });
    rerender(cx);
    click(cx, "content");
    assert!(below.borrow().is_empty());
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn escape_reports_close(cx: &mut TestAppContext) {
    let (cx, changes) = popover_window(cx, true, full_probe);
    cx.simulate_keystrokes("escape");
    assert_eq!(*changes.borrow(), vec![false]);
}

/// A window with an open popover holding an input, and the state of that input.
fn input_window(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, Log<bool>, Entity<InputState>) {
    let state = cx.new(InputState::new);
    let changes: Log<bool> = Log::default();
    let (log, input) = (changes.clone(), state.clone());
    let cx = open_window(cx, move |_, _| {
        let field = div()
            .debug_selector(|| "input".into())
            .child(Input::new().state(&input));
        placed(popover(true, &log, PopoverContent::new().child(field)))
    });
    rerender(cx);
    (cx, changes, state)
}

#[gpui::test]
fn escape_in_focused_input_reports_close(cx: &mut TestAppContext) {
    let (cx, changes, _) = input_window(cx);
    click(cx, "input");
    cx.simulate_keystrokes("escape");
    assert_eq!(*changes.borrow(), vec![false]);
}

#[gpui::test]
fn input_in_content_takes_typed_text(cx: &mut TestAppContext) {
    let (cx, changes, state) = input_window(cx);
    click(cx, "input");
    cx.simulate_input("abc");
    let text = cx.update(|_, cx| state.read(cx).text().to_string());
    assert!(text.ends_with("abc"), "{text}");
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn closing_popover_restores_previous_focus(cx: &mut TestAppContext) {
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
                Popover::new()
                    .open(open_flag.get())
                    .trigger("Open")
                    .child(PopoverContent::new().child("Content")),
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
