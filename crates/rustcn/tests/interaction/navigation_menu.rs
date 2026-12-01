//! Window tests of `NavigationMenu`.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{
    AnyElement, FontWeight, Modifiers, Point, TestAppContext, VisualTestContext, canvas, div,
    point, prelude::*, px,
};
use rustcn::{Button, NavigationMenu, NavigationMenuItem, NavigationMenuLink, Theme};

use crate::support::{Log, click, measure, open_window, rerender};

type Painted = Rc<Cell<bool>>;

/// Where the row of a placed menu starts.
const ROW: Point<gpui::Pixels> = point(px(300.), px(200.));

/// Moves the pointer to the center of the element `selector`.
fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect("element was not rendered");
    move_to(cx, bounds.center());
}

fn move_to(cx: &mut VisualTestContext, position: Point<gpui::Pixels>) {
    cx.simulate_mouse_move(position, None, Modifiers::none());
}

/// Moves the pointer to the top left corner of the window, away from the menu.
fn leave(cx: &mut VisualTestContext) {
    move_to(cx, point(px(1.), px(1.)));
}

/// Lets `ms` milliseconds pass and draws the next frame.
fn wait(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    rerender(cx);
}

/// Hovers `trigger` until its content opens, and draws it at its place.
fn open(cx: &mut VisualTestContext, trigger: &'static str) {
    hover(cx, trigger);
    wait(cx, 50);
    rerender(cx);
}

/// Whether the next frame paints the content probed by `painted`.
fn rendered(cx: &mut VisualTestContext, painted: &Painted) -> bool {
    painted.set(false);
    rerender(cx);
    painted.get()
}

/// A trigger label that tests can find.
fn label(selector: &'static str, text: &'static str) -> impl IntoElement {
    div().debug_selector(move || selector.into()).child(text)
}

/// A 200x100 content block that records when it is painted.
fn content(selector: &'static str, painted: &Painted) -> impl IntoElement {
    let probe = painted.clone();
    div()
        .debug_selector(move || selector.into())
        .w(px(200.))
        .h(px(100.))
        .child(canvas(|_, _, _| (), move |_, _, _, _| probe.set(true)))
}

/// An item whose trigger is labelled `trigger-<ix>` and whose content is `content-<ix>`.
fn item(ix: usize, painted: &Painted) -> NavigationMenuItem {
    let (trigger, body) = [("trigger-0", "content-0"), ("trigger-1", "content-1")][ix];
    NavigationMenuItem::new()
        .trigger(label(trigger, "Item"))
        .child(content(body, painted))
}

/// The menu with its row 200px from the top and 300px from the left of the window.
fn placed(menu: NavigationMenu) -> AnyElement {
    div()
        .flex()
        .items_start()
        .pt(ROW.y)
        .pl(ROW.x)
        .child(menu)
        .into_any_element()
}

/// A placed menu with two items, whose contents report their paints.
fn two_items(first: &Painted, second: &Painted) -> AnyElement {
    placed(
        NavigationMenu::new()
            .child(item(0, first))
            .child(item(1, second)),
    )
}

fn open_menu<'a>(cx: &'a mut TestAppContext, painted: &Painted) -> &'a mut VisualTestContext {
    let (first, second) = (painted.clone(), Painted::default());
    open_window(cx, move |_, _| two_items(&first, &second))
}

fn single_trigger_width(cx: &mut TestAppContext) -> gpui::Pixels {
    measure(cx, || {
        NavigationMenu::new()
            .child(NavigationMenuItem::new().trigger("Item"))
            .into_any_element()
    })
    .width
}

#[gpui::test]
fn items_sit_in_one_row_without_gap(cx: &mut TestAppContext) {
    let one = single_trigger_width(cx);
    let both = measure(cx, || {
        NavigationMenu::new()
            .child(NavigationMenuItem::new().trigger("Item"))
            .child(NavigationMenuItem::new().trigger("Item"))
            .into_any_element()
    });
    assert_eq!(both.width, one + one);
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    let first = cx
        .debug_bounds("trigger-0")
        .expect("trigger was not rendered");
    let second = cx
        .debug_bounds("trigger-1")
        .expect("trigger was not rendered");
    assert_eq!(second.left() - first.left(), one);
    assert_eq!(second.top(), first.top());
}

#[gpui::test]
fn trigger_is_36px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        NavigationMenu::new()
            .child(NavigationMenuItem::new().trigger("Getting started"))
            .into_any_element()
    });
    assert_eq!(size.height, px(36.));
}

#[gpui::test]
fn hovering_trigger_opens_content_after_delay(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    hover(cx, "trigger-0");
    wait(cx, 49);
    assert!(!rendered(cx, &painted));
    wait(cx, 1);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn leaving_trigger_and_content_closes_after_delay(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    open(cx, "trigger-0");
    leave(cx);
    wait(cx, 49);
    assert!(rendered(cx, &painted));
    wait(cx, 1);
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn hovering_content_keeps_it_open(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    open(cx, "trigger-0");
    let body = cx
        .debug_bounds("content-0")
        .expect("content was not rendered");
    move_to(cx, point(body.left() + px(10.), body.top() - px(8.)));
    hover(cx, "content-0");
    wait(cx, 1000);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn hovering_another_trigger_switches_content_at_once(cx: &mut TestAppContext) {
    let (first, second) = (Painted::default(), Painted::default());
    let (a, b) = (first.clone(), second.clone());
    let cx = open_window(cx, move |_, _| two_items(&a, &b));
    open(cx, "trigger-0");
    hover(cx, "trigger-1");
    cx.run_until_parked();
    first.set(false);
    second.set(false);
    rerender(cx);
    assert!(second.get());
    assert!(!first.get());
    wait(cx, 1000);
    assert!(rendered(cx, &second));
}

#[gpui::test]
fn clicking_trigger_pins_content_open(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    click(cx, "trigger-0");
    leave(cx);
    wait(cx, 1000);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn clicking_pinned_trigger_closes_content(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    click(cx, "trigger-0");
    wait(cx, 1000);
    assert!(rendered(cx, &painted));
    click(cx, "trigger-0");
    cx.run_until_parked();
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn mouse_down_outside_closes_content(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    click(cx, "trigger-0");
    rerender(cx);
    cx.simulate_click(point(px(20.), px(500.)), Modifiers::none());
    cx.run_until_parked();
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn content_opens_8px_below_trigger_start_aligned(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let cx = open_menu(cx, &painted);
    open(cx, "trigger-0");
    let body = cx
        .debug_bounds("content-0")
        .expect("content was not rendered");
    assert_eq!(body.top(), ROW.y + px(36.) + px(8.) + px(4.));
    assert_eq!(body.left(), ROW.x + px(4.));
}

#[gpui::test]
fn content_stays_inside_window(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .size_full()
            .flex()
            .items_start()
            .justify_end()
            .pt(px(200.))
            .child(NavigationMenu::new().child(item(0, &probe)))
            .into_any_element()
    });
    open(cx, "trigger-0");
    let window = cx.update(|window, _| window.viewport_size());
    let body = cx
        .debug_bounds("content-0")
        .expect("content was not rendered");
    assert!(
        body.right() <= window.width - px(5.) - px(4.),
        "{body:?} in {window:?}"
    );
}

#[gpui::test]
fn open_content_blocks_clicks_below_it(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let log = below.clone();
    let painted = Painted::default();
    let probe = painted.clone();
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
            .child(
                div()
                    .absolute()
                    .top(ROW.y)
                    .left(ROW.x)
                    .child(NavigationMenu::new().child(item(0, &probe))),
            )
            .into_any_element()
    });
    open(cx, "trigger-0");
    click(cx, "content-0");
    assert!(below.borrow().is_empty());
}

#[gpui::test]
fn disabled_trigger_never_opens(cx: &mut TestAppContext) {
    let painted = Painted::default();
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| {
        placed(NavigationMenu::new().child(item(0, &probe).disabled(true)))
    });
    hover(cx, "trigger-0");
    wait(cx, 1000);
    assert!(!rendered(cx, &painted));
    click(cx, "trigger-0");
    wait(cx, 1000);
    assert!(!rendered(cx, &painted));
}

#[gpui::test]
fn item_without_trigger_shows_children_in_row(cx: &mut TestAppContext) {
    let one = single_trigger_width(cx);
    let cx = open_window(cx, |_, _| {
        placed(
            NavigationMenu::new()
                .child(NavigationMenuItem::new().trigger("Item"))
                .child(
                    NavigationMenuItem::new().child(
                        div()
                            .debug_selector(|| "docs".into())
                            .h(px(36.))
                            .child("Docs"),
                    ),
                ),
        )
    });
    let docs = cx.debug_bounds("docs").expect("child was not rendered");
    assert_eq!(docs.left(), ROW.x + one);
    assert_eq!(docs.top(), ROW.y);
}

/// A placed menu whose single item holds a link that logs its clicks.
fn menu_with_link(clicks: &Log<()>, painted: &Painted) -> AnyElement {
    let log = clicks.clone();
    placed(
        NavigationMenu::new().child(
            item(0, painted).child(
                NavigationMenuLink::new()
                    .on_click(move |_, _, _| log.borrow_mut().push(()))
                    .child(label("link", "Introduction")),
            ),
        ),
    )
}

#[gpui::test]
fn link_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let (log, painted) = (clicks.clone(), Painted::default());
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| menu_with_link(&log, &probe));
    click(cx, "trigger-0");
    rerender(cx);
    click(cx, "link");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn clicking_link_keeps_content_open(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let (log, painted) = (clicks.clone(), Painted::default());
    let probe = painted.clone();
    let cx = open_window(cx, move |_, _| menu_with_link(&log, &probe));
    click(cx, "trigger-0");
    rerender(cx);
    click(cx, "link");
    wait(cx, 1000);
    assert!(rendered(cx, &painted));
}

#[gpui::test]
fn trigger_style_link_is_36px_high(cx: &mut TestAppContext) {
    let link = measure(cx, || {
        NavigationMenuLink::new()
            .trigger_style(true)
            .child("Docs")
            .into_any_element()
    });
    let text = measure(cx, || {
        div()
            .text_size(Theme::light().text_sm)
            .font_weight(FontWeight::MEDIUM)
            .child("Docs")
            .into_any_element()
    });
    assert_eq!(link.height, px(36.));
    assert_eq!(link.width, text.width + px(16.));
}

#[gpui::test]
fn style_attributes_style_the_row(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        NavigationMenu::new()
            .w(px(500.))
            .child(NavigationMenuItem::new().trigger("Item"))
            .into_any_element()
    });
    assert_eq!(size.width, px(500.));
}
