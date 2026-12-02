//! Window tests of `Trace`.

use std::{cell::RefCell, rc::Rc};

use gpui::{StyledText, TestAppContext, TextLayout, div, prelude::*, px};
use rustcn::{
    Icon, IconName, Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger,
    TraceIcon, TraceLine, TraceTitle,
};

use crate::support::{Log, click, measure, open_window, rerender, target};

fn icon() -> TraceIcon {
    TraceIcon::new().child(Icon::new(IconName::Search))
}

fn line() -> TraceLine {
    TraceLine::new()
        .child(icon())
        .child(TraceTitle::new().child(""))
}

fn collapsible(open: bool, content: TraceCollapsibleContent) -> TraceCollapsible {
    TraceCollapsible::new()
        .open(open)
        .child(TraceCollapsibleTrigger::new().child(line()))
        .child(content)
}

#[gpui::test]
fn line_is_20px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || line().into_any_element());
    assert_eq!((size.width, size.height), (px(24.), px(20.)));
}

#[gpui::test]
fn icon_after_title_sits_4px_closer(cx: &mut TestAppContext) {
    let after = measure(cx, || {
        TraceLine::new()
            .child(TraceTitle::new())
            .child(icon())
            .into_any_element()
    });
    assert_eq!(after.width, px(20.));
}

#[gpui::test]
fn icon_before_title_keeps_the_gap(cx: &mut TestAppContext) {
    let before = measure(cx, || {
        TraceLine::new()
            .child(icon())
            .child(TraceTitle::new())
            .into_any_element()
    });
    assert_eq!(before.width, px(24.));
}

#[gpui::test]
fn long_title_stays_on_one_line(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        div()
            .w(px(200.))
            .child(
                TraceLine::new()
                    .child(icon())
                    .child(TraceTitle::new().child("a".repeat(200))),
            )
            .into_any_element()
    });
    assert_eq!(size.height, px(20.));
    assert!(size.width <= px(200.), "{:?}", size.width);
}

#[gpui::test]
fn trace_rows_are_8px_apart(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Trace::new()
            .w(px(100.))
            .child(line())
            .child(line())
            .into_any_element()
    });
    assert_eq!(size.height, px(48.));
}

#[gpui::test]
fn clicking_line_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "line",
            TraceLine::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child(icon()),
        )
        .into_any_element()
    });
    click(cx, "line");
    assert_eq!(clicks.borrow().len(), 1);
}

fn reported_value(cx: &mut TestAppContext, open: bool) -> Vec<bool> {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "trigger",
            TraceCollapsible::new()
                .size_full()
                .open(open)
                .on_open_change(move |open, _, _| log.borrow_mut().push(open))
                .child(TraceCollapsibleTrigger::new().size_full().child(line())),
        )
        .into_any_element()
    });
    click(cx, "trigger");
    values.borrow().clone()
}

#[gpui::test]
fn clicking_trigger_reports_opposite_value(cx: &mut TestAppContext) {
    assert_eq!(reported_value(cx, false), vec![true]);
    assert_eq!(reported_value(cx, true), vec![false]);
}

#[gpui::test]
fn clicking_trigger_does_not_call_line_handler(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let clicks: Log<()> = Log::default();
    let (open_log, click_log) = (values.clone(), clicks.clone());
    let cx = open_window(cx, move |_, _| {
        let open_log = open_log.clone();
        let click_log = click_log.clone();
        target(
            "trigger",
            TraceCollapsible::new()
                .size_full()
                .on_open_change(move |open, _, _| open_log.borrow_mut().push(open))
                .child(
                    TraceCollapsibleTrigger::new().size_full().child(
                        TraceLine::new()
                            .flex_1()
                            .h_full()
                            .on_click(move |_, _, _| click_log.borrow_mut().push(()))
                            .child(icon()),
                    ),
                ),
        )
        .into_any_element()
    });
    click(cx, "trigger");
    assert_eq!(*values.borrow(), vec![true]);
    assert!(clicks.borrow().is_empty());
}

#[gpui::test]
fn trigger_adds_chevron_4px_after_line(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        TraceCollapsibleTrigger::new()
            .child(line())
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(44.), px(20.)));
}

#[gpui::test]
fn open_content_adds_8px_above_and_4px_below(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        collapsible(
            true,
            TraceCollapsibleContent::new().child(div().w(px(40.)).h(px(60.))),
        )
        .w(px(100.))
        .into_any_element()
    });
    assert_eq!(size.height, px(92.));
}

#[gpui::test]
fn closed_content_takes_no_space(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        collapsible(
            false,
            TraceCollapsibleContent::new().child(div().w(px(40.)).h(px(60.))),
        )
        .w(px(100.))
        .into_any_element()
    });
    assert_eq!(size.height, px(20.));
}

#[gpui::test]
fn content_style_applies_to_the_inner_box(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        collapsible(
            true,
            TraceCollapsibleContent::new()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().size(px(10.)))
                .child(div().size(px(10.))),
        )
        .w(px(100.))
        .into_any_element()
    });
    assert_eq!(size.height, px(60.));
}

/// Renders a line with `title` in a trace `width` wide and returns the title as laid out
/// after the frames that measure it.
fn laid_out_title(cx: &mut TestAppContext, title: &'static str, width: f32) -> String {
    let layout: Rc<RefCell<Option<TextLayout>>> = Rc::default();
    let slot = layout.clone();
    let cx = open_window(cx, move |_, _| {
        let text = StyledText::new(title);
        slot.borrow_mut().replace(text.layout().clone());
        Trace::new()
            .w(px(width))
            .child(
                TraceLine::new()
                    .child(icon())
                    .child(TraceTitle::new().child(text)),
            )
            .into_any_element()
    });
    rerender(cx);
    rerender(cx);
    let text = layout.borrow().as_ref().map(TextLayout::text);
    text.unwrap_or_default()
}

#[gpui::test]
fn title_that_fits_is_not_cut(cx: &mut TestAppContext) {
    assert_eq!(laid_out_title(cx, "Ran pnpm test", 200.), "Ran pnpm test");
}

#[gpui::test]
fn long_title_is_cut_with_an_ellipsis(cx: &mut TestAppContext) {
    let full = "Edited components/settings/notification-preferences-form.tsx";
    let title = laid_out_title(cx, full, 100.);
    assert!(title.ends_with('…'), "{title}");
    assert!(title.len() < full.len(), "{title}");
}
