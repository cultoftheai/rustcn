//! Interaction tests driving components through a GPUI test window.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, Entity, Focusable, IntoElement, Modifiers, Render, SharedString, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use rustcn::{
    Accordion, AccordionItem, Alert, Button, Checkbox, Dialog, Input, InputEvent, InputState,
};

type Log<T> = Rc<RefCell<Vec<T>>>;
type BuildFn = dyn Fn(&mut Window, &mut Context<Harness>) -> gpui::AnyElement;

/// A test view rendering whatever its closure builds.
struct Harness {
    build: Box<BuildFn>,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.build)(window, cx))
    }
}

fn open_window(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut Context<Harness>) -> gpui::AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(rustcn::init);
    let (_, cx) = cx.add_window_view(|_, _| Harness {
        build: Box::new(build),
    });
    cx.run_until_parked();
    cx
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect("element was not rendered");
    cx.simulate_click(bounds.center(), Modifiers::none());
}

fn target(selector: &'static str, element: impl IntoElement) -> impl IntoElement {
    div()
        .debug_selector(move || selector.into())
        .w(px(100.))
        .h(px(40.))
        .child(element)
}

#[gpui::test]
fn button_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            Button::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn disabled_button_ignores_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            Button::new()
                .size_full()
                .disabled(true)
                .on_click(move |_, _, _| log.borrow_mut().push(())),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert!(clicks.borrow().is_empty());
}

#[gpui::test]
fn alert_action_button_receives_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Alert::new()
            .title("Dark mode is now available")
            .action(target(
                "action",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(()))
                    .child("Enable"),
            ))
            .into_any_element()
    });
    click(cx, "action");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn checkbox_reports_toggled_value(cx: &mut TestAppContext) {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "checkbox",
            Checkbox::new()
                .checked(false)
                .on_change(move |checked, _, _| log.borrow_mut().push(checked))
                .child("Accept"),
        )
        .into_any_element()
    });
    click(cx, "checkbox");
    assert_eq!(*values.borrow(), vec![true]);
}

#[gpui::test]
fn dialog_backdrop_closes_and_occludes_content_below(cx: &mut TestAppContext) {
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
                Dialog::new()
                    .open(true)
                    .title("Title")
                    .on_close(move |_, _| close_log.borrow_mut().push(()))
                    .child(target("body", "Body")),
            )
            .into_any_element()
    });
    click(cx, "body");
    assert!(closes.borrow().is_empty());
    click(cx, "below");
    assert!(below.borrow().is_empty());
    assert_eq!(closes.borrow().len(), 1);
}

#[gpui::test]
fn typing_edits_text_and_enter_submits(cx: &mut TestAppContext) {
    let events: Log<InputEvent> = Log::default();
    let state: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let slot = state.clone();
    let cx = open_window(cx, move |window, cx| {
        let state = slot
            .borrow_mut()
            .get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx)))
            .clone();
        Input::new()
            .state(&state)
            .placeholder("Name")
            .into_any_element()
    });
    let state = state.borrow().clone().unwrap();
    let log = events.clone();
    cx.update(|window, cx| {
        window.focus(&state.focus_handle(cx));
        cx.subscribe(&state, move |_, event: &InputEvent, _| {
            log.borrow_mut().push(event.clone())
        })
        .detach();
    });
    cx.run_until_parked();

    cx.simulate_input("hello");
    cx.simulate_keystrokes("backspace left delete enter");

    assert_eq!(state.read_with(cx, |state, _| state.text()), "hel");
    assert_eq!(
        events.borrow().first(),
        Some(&InputEvent::Change("h".into()))
    );
    assert_eq!(
        events.borrow().last(),
        Some(&InputEvent::Submit("hel".into()))
    );
}

#[gpui::test]
fn clicking_empty_input_over_placeholder_then_typing_inserts_text(cx: &mut TestAppContext) {
    let state: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let slot = state.clone();
    let cx = open_window(cx, move |window, cx| {
        let state = slot
            .borrow_mut()
            .get_or_insert_with(|| cx.new(|cx| InputState::new(window, cx)))
            .clone();
        target(
            "input",
            Input::new()
                .state(&state)
                .placeholder("What needs to be done?"),
        )
        .into_any_element()
    });
    let state = state.borrow().clone().unwrap();

    click(cx, "input");
    cx.simulate_input("milk");

    assert_eq!(state.read_with(cx, |state, _| state.text()), "milk");
}

fn measure(
    cx: &mut TestAppContext,
    build: impl Fn() -> gpui::AnyElement + 'static,
) -> gpui::Size<gpui::Pixels> {
    let cx = open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(div().debug_selector(|| "measured".into()).child(build()))
            .into_any_element()
    });
    cx.debug_bounds("measured")
        .expect("element was not rendered")
        .size
}

#[gpui::test]
fn clicking_trigger_reports_new_value(cx: &mut TestAppContext) {
    let values: Log<Vec<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "accordion",
            Accordion::new()
                .on_change(move |value, _, _| log.borrow_mut().push(value))
                .child(AccordionItem::new().value("a").trigger("A").child("Body")),
        )
        .into_any_element()
    });
    click(cx, "accordion");
    assert_eq!(*values.borrow(), vec![vec![SharedString::from("a")]]);
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let values: Log<Vec<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "accordion",
            Accordion::new()
                .on_change(move |value, _, _| log.borrow_mut().push(value))
                .child(AccordionItem::new().value("a").trigger("A").disabled(true)),
        )
        .into_any_element()
    });
    click(cx, "accordion");
    assert!(values.borrow().is_empty());
}

#[gpui::test]
fn accordion_fills_its_parent_width(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        target(
            "parent",
            div().flex().child(
                Accordion::new().child(
                    AccordionItem::new()
                        .value("a")
                        .trigger(div().debug_selector(|| "label".into()).w_full().child("A")),
                ),
            ),
        )
        .into_any_element()
    });
    let width = cx
        .debug_bounds("label")
        .expect("element was not rendered")
        .size
        .width;
    let trigger_border = px(2.);
    assert_eq!(width, px(100.) - trigger_border);
}

#[gpui::test]
fn open_item_is_taller_than_closed_item(cx: &mut TestAppContext) {
    let item = || AccordionItem::new().value("a").trigger("A").child("Body");
    let closed = measure(cx, move || {
        Accordion::new().child(item()).into_any_element()
    });
    let open = measure(cx, move || {
        Accordion::new()
            .value(["a"])
            .child(item())
            .into_any_element()
    });
    assert!(open.height > closed.height);
}

#[gpui::test]
fn items_are_separated_by_one_pixel_border(cx: &mut TestAppContext) {
    let one = measure(cx, || {
        Accordion::new()
            .child(AccordionItem::new().value("a").trigger("A"))
            .into_any_element()
    });
    let two = measure(cx, || {
        Accordion::new()
            .child(AccordionItem::new().value("a").trigger("A"))
            .child(AccordionItem::new().value("b").trigger("B"))
            .into_any_element()
    });
    let separator = two.height - one.height * 2.;
    assert!(separator >= px(1.) && separator < px(2.), "{separator:?}");
}
