//! Window tests of `Tooltip`.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{AnyElement, Modifiers, TestAppContext, VisualTestContext, canvas, div, prelude::*, px};
use rustcn::{Button, Tooltip, TooltipAlign, TooltipSide};

use crate::support::{Log, click, open_window, rerender, target};

/// Moves the pointer to the center of the element `selector`.
fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect("element was not rendered");
    cx.simulate_mouse_move(bounds.center(), None, Modifiers::none());
}

/// Moves the pointer to the top left corner of the window, away from every tooltip.
fn leave(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(gpui::point(px(1.), px(1.)), None, Modifiers::none());
}

/// Lets `ms` milliseconds pass and draws the next frame.
fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    rerender(cx);
}

/// Hovers the trigger until the tooltip opens, and draws it at its place.
fn open(cx: &mut VisualTestContext) {
    hover(cx, "trigger");
    wait(cx, 0);
    rerender(cx);
}

type Painted = Rc<Cell<bool>>;

/// A tooltip whose trigger is the 100x40 target `trigger` and whose content is `content`.
fn tooltip() -> Tooltip {
    Tooltip::new().trigger(target("trigger", "Hover")).child(
        div()
            .debug_selector(|| "content".into())
            .child("Add to library"),
    )
}

/// The tooltip placed 200px from the top and 300px from the left of the window.
fn placed(tooltip: Tooltip) -> AnyElement {
    div()
        .flex()
        .items_start()
        .pt(px(200.))
        .pl(px(300.))
        .child(tooltip)
        .into_any_element()
}

/// `tooltip` with a probe that records when the popup is painted.
fn probed(tooltip: Tooltip, painted: &Painted) -> AnyElement {
    let probe = painted.clone();
    placed(tooltip.child(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true))))
}

/// Whether the next frame paints the popup. The debug bounds of an element stay after it is
/// gone, so only a paint shows that the popup is still there.
fn rendered(cx: &mut VisualTestContext, painted: &Painted) -> bool {
    painted.set(false);
    rerender(cx);
    painted.get()
}

/// Opens a window with the default tooltip and a probe, and returns the probe.
fn probed_window(cx: &mut TestAppContext) -> (&mut VisualTestContext, Painted) {
    probed_window_with(cx, tooltip)
}

fn probed_window_with(
    cx: &mut TestAppContext,
    build: fn() -> Tooltip,
) -> (&mut VisualTestContext, Painted) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| probed(build(), &probe));
    (cx, painted)
}

#[gpui::test]
fn hovering_trigger_opens_tooltip(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window(cx);
    assert!(!rendered(cx, &painted));
    hover(cx, "trigger");
    wait(cx, 0);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn leaving_trigger_closes_tooltip_after_fade(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window(cx);
    open(cx);
    leave(cx);
    wait(cx, 149);
    assert!(rendered(cx, &painted));
    wait(cx, 1);
    wait(cx, 0);
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn entering_during_fade_out_keeps_tooltip(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window(cx);
    open(cx);
    leave(cx);
    wait(cx, 100);
    hover(cx, "trigger");
    wait(cx, 200);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn delayed_tooltip_opens_after_delay(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window_with(cx, || tooltip().delay(Duration::from_millis(500)));
    hover(cx, "trigger");
    wait(cx, 499);
    assert!(!rendered(cx, &painted));
    wait(cx, 1);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn pressing_trigger_closes_tooltip_until_pointer_returns(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window(cx);
    open(cx);
    click(cx, "trigger");
    wait(cx, 0);
    assert!(!rendered(cx, &painted));
    leave(cx);
    hover(cx, "trigger");
    wait(cx, 0);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn tooltip_trigger_receives_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Tooltip::new()
            .trigger(target(
                "trigger",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(())),
            ))
            .child("Add to library")
            .into_any_element()
    });
    click(cx, "trigger");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn disabled_button_trigger_opens_tooltip(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window_with(cx, || {
        Tooltip::new()
            .trigger(target("trigger", Button::new().size_full().disabled(true)))
            .child("This feature is currently unavailable")
    });
    hover(cx, "trigger");
    wait(cx, 0);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn moving_onto_tooltip_closes_it(cx: &mut TestAppContext) {
    let (cx, painted) = probed_window(cx);
    open(cx);
    hover(cx, "content");
    wait(cx, 150);
    wait(cx, 0);
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn tooltip_near_the_window_top_opens_below_the_trigger(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .items_start()
            .pt(px(8.))
            .pl(px(300.))
            .child(tooltip().side(TooltipSide::Top))
            .into_any_element()
    });
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.top(), trigger.bottom() + px(4.) + px(6.));
}

#[gpui::test]
fn default_tooltip_opens_4px_above_trigger_centered(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| placed(tooltip()));
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.bottom(), trigger.top() - px(4.) - px(6.));
    assert!(
        (content.center().x - trigger.center().x).abs() <= px(0.5),
        "{content:?} over {trigger:?}"
    );
}

#[gpui::test]
fn tooltip_stays_inside_window(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .size_full()
            .flex()
            .justify_end()
            .pt(px(200.))
            .child(tooltip().side(TooltipSide::Right))
            .into_any_element()
    });
    open(cx);
    let window = cx.update(|window, _| window.viewport_size());
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert!(
        content.right() <= window.width - px(5.) - px(12.),
        "{content:?} in {window:?}"
    );
}

#[gpui::test]
fn tooltip_is_inset_12px_and_6px(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| placed(tooltip().align(TooltipAlign::Start)));
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.left(), trigger.left() + px(12.));
    assert_eq!(content.bottom(), trigger.top() - px(4.) - px(6.));
    assert_eq!(content.size.height, px(16.));
}

#[gpui::test]
fn long_tooltip_wraps_at_320px(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        placed(
            Tooltip::new().trigger(target("trigger", "Hover")).child(
                div()
                    .debug_selector(|| "content".into())
                    .child("Add to library. ".repeat(12)),
            ),
        )
    });
    open(cx);
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert!(content.size.width <= px(296.), "{content:?}");
    assert!(content.size.height > px(16.), "{content:?}");
}

#[gpui::test]
fn style_attributes_style_the_tooltip(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        placed(
            Tooltip::new()
                .w(px(200.))
                .trigger(target("trigger", "Hover"))
                .child(
                    div()
                        .w_full()
                        .debug_selector(|| "content".into())
                        .child("Add to library"),
                ),
        )
    });
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.size.width, px(176.));
    assert_eq!(trigger.size.width, px(100.));
}
