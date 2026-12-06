//! Window tests of `HoverCard`.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{AnyElement, Modifiers, TestAppContext, VisualTestContext, canvas, div, prelude::*, px};
use rustcn::{Button, HoverCard, HoverCardSide};

use crate::support::{Log, click, open_window, rerender, target};

/// Moves the pointer to the center of the element `selector`.
fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect("element was not rendered");
    cx.simulate_mouse_move(bounds.center(), None, Modifiers::none());
}

/// Moves the pointer to the top left corner of the window, away from every card.
fn leave(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(gpui::point(px(1.), px(1.)), None, Modifiers::none());
}

/// Lets `ms` milliseconds pass and draws the next frame.
fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    rerender(cx);
}

/// Hovers the trigger until the card opens, and draws it at its place.
fn open(cx: &mut VisualTestContext) {
    hover(cx, "trigger");
    wait(cx, 600);
    rerender(cx);
}

type Painted = Rc<Cell<bool>>;

/// A card whose trigger is the 100x40 target `trigger` and whose content is `content`.
fn card() -> HoverCard {
    HoverCard::new().trigger(target("trigger", "Hover")).child(
        div()
            .w_full()
            .debug_selector(|| "content".into())
            .child("Content"),
    )
}

/// The card placed 200px from the top and 300px from the left of the window.
fn placed(card: HoverCard) -> AnyElement {
    div()
        .flex()
        .items_start()
        .pt(px(200.))
        .pl(px(300.))
        .child(card)
        .into_any_element()
}

/// The card of `card` with a probe that records when the card is painted.
fn probed(painted: &Painted) -> AnyElement {
    let probe = painted.clone();
    placed(card().child(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true))))
}

/// Whether the next frame paints the card. The debug bounds of an element stay after it is
/// gone, so only a paint shows that the card is still there.
fn rendered(cx: &mut VisualTestContext, painted: &Painted) -> bool {
    painted.set(false);
    rerender(cx);
    painted.get()
}

#[gpui::test]
fn hovering_trigger_opens_card_after_delay(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| probed(&probe));
    hover(cx, "trigger");
    wait(cx, 599);
    assert!(!rendered(cx, &painted));
    wait(cx, 1);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn leaving_trigger_closes_card_after_close_delay(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| probed(&probe));
    open(cx);
    leave(cx);
    wait(cx, 299);
    assert!(rendered(cx, &painted));
    wait(cx, 1);
    wait(cx, 100);
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn hovering_card_keeps_it_open(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| probed(&probe));
    open(cx);
    hover(cx, "content");
    wait(cx, 1000);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn closing_card_fades_out_then_disappears(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| probed(&probe));
    open(cx);
    leave(cx);
    wait(cx, 300);
    assert!(rendered(cx, &painted));
    hover(cx, "content");
    wait(cx, 100);
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn hover_card_trigger_receives_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        HoverCard::new()
            .trigger(target(
                "trigger",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(())),
            ))
            .child("Content")
            .into_any_element()
    });
    click(cx, "trigger");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn default_card_opens_4px_below_trigger_centered(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| placed(card()));
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.top(), trigger.bottom() + px(4.) + px(10.));
    assert_eq!(content.center().x, trigger.center().x);
}

#[gpui::test]
fn card_is_256px_wide_with_10px_padding(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| placed(card()));
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.size.width, px(236.));
    assert_eq!(content.left(), trigger.center().x - px(128.) + px(10.));
}

#[gpui::test]
fn card_near_the_window_bottom_opens_above_the_trigger(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_end()
            .items_center()
            .pb(px(8.))
            .child(card())
            .into_any_element()
    });
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.bottom(), trigger.top() - px(4.) - px(10.));
}

#[gpui::test]
fn card_stays_inside_window(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .size_full()
            .flex()
            .justify_end()
            .pt(px(200.))
            .child(card().side(HoverCardSide::Right))
            .into_any_element()
    });
    open(cx);
    let window = cx.update(|window, _| window.viewport_size());
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert!(
        content.right() <= window.width - px(5.) - px(10.),
        "{content:?} in {window:?}"
    );
}

#[gpui::test]
fn style_attributes_style_the_card(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| placed(card().w(px(320.))));
    open(cx);
    let trigger = cx
        .debug_bounds("trigger")
        .expect("trigger was not rendered");
    let content = cx
        .debug_bounds("content")
        .expect("content was not rendered");
    assert_eq!(content.size.width, px(300.));
    assert_eq!(trigger.size.width, px(100.));
}

#[gpui::test]
fn open_card_blocks_clicks_below_it(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let log = below.clone();
    let cx = open_window(cx, move |_, _| {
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
            .child(div().absolute().top(px(200.)).left(px(300.)).child(card()))
            .into_any_element()
    });
    open(cx);
    click(cx, "content");
    assert!(below.borrow().is_empty());
}
