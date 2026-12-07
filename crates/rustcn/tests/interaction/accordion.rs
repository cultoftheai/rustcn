//! Window tests of `Accordion`.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{SharedString, TestAppContext, VisualTestContext, div, prelude::*, px};
use rustcn::{Accordion, AccordionItem};

use crate::support::{Log, click, measure, open_window, rerender, target};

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

fn label_width(cx: &mut TestAppContext, disabled: bool) -> gpui::Pixels {
    let cx = open_window(cx, move |_, _| {
        target(
            "parent",
            div().flex().child(
                Accordion::new().child(
                    AccordionItem::new()
                        .value("a")
                        .disabled(disabled)
                        .trigger(div().debug_selector(|| "label".into()).w_full().child("A")),
                ),
            ),
        )
        .into_any_element()
    });
    cx.debug_bounds("label")
        .expect("element was not rendered")
        .size
        .width
}

#[gpui::test]
fn accordion_fills_its_parent_width(cx: &mut TestAppContext) {
    let trigger_border = px(2.);
    let chevron = px(16.);
    assert_eq!(label_width(cx, false), px(100.) - trigger_border - chevron);
}

#[gpui::test]
fn disabled_item_keeps_chevron_space(cx: &mut TestAppContext) {
    let trigger_border = px(2.);
    let chevron = px(16.);
    assert_eq!(label_width(cx, true), px(100.) - trigger_border - chevron);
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
fn closed_item_is_42px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Accordion::new()
            .child(AccordionItem::new().value("a").trigger("A"))
            .into_any_element()
    });
    assert_eq!(size.height, px(42.));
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

type Probe = Rc<Cell<gpui::Pixels>>;

fn toggled_accordion(
    cx: &mut TestAppContext,
    open: Rc<Cell<bool>>,
) -> (&mut VisualTestContext, Probe) {
    let probe = Probe::default();
    let height = probe.clone();
    let cx = open_window(cx, move |_, _| {
        let value = if open.get() { vec!["a"] } else { vec![] };
        let height = height.clone();
        div()
            .on_children_prepainted(move |bounds, _, _| height.set(bounds[0].size.height))
            .child(
                Accordion::new().value(value).child(
                    AccordionItem::new()
                        .value("a")
                        .trigger("A")
                        .child(div().h(px(60.)).child("Body")),
                ),
            )
            .into_any_element()
    });
    (cx, probe)
}

#[gpui::test]
fn opening_item_unfolds_then_stays_open(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(false));
    let (cx, height) = toggled_accordion(cx, open.clone());
    let closed = height.get();

    open.set(true);
    rerender(cx);
    let unfolding = height.get();

    cx.executor().advance_clock(Duration::from_millis(200));
    rerender(cx);
    let open_height = height.get();
    assert!(
        unfolding < open_height - px(30.),
        "{unfolding:?} unfolded at once"
    );
    assert_eq!(open_height, closed + px(70.));
}

#[gpui::test]
fn closing_item_folds_then_disappears(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let (cx, height) = toggled_accordion(cx, open.clone());
    let full = height.get();

    open.set(false);
    rerender(cx);
    let folding = height.get();
    assert!(folding > full - px(30.), "{folding:?} folded at once");

    cx.executor().advance_clock(Duration::from_millis(200));
    rerender(cx);
    assert_eq!(height.get(), full - px(70.));
}

#[gpui::test]
fn keys_move_between_enabled_triggers_and_toggle_them(cx: &mut TestAppContext) {
    let values: Log<Vec<SharedString>> = Log::default();
    let log = values.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let item = |value: &'static str| {
            AccordionItem::new()
                .value(value)
                .trigger(div().debug_selector(move || value.into()).child(value))
        };
        Accordion::new()
            .on_change(move |value, _, _| log.borrow_mut().push(value))
            .child(item("a"))
            .child(item("b").disabled(true))
            .child(item("c"))
            .into_any_element()
    });
    click(cx, "a");
    values.borrow_mut().clear();
    cx.simulate_keystrokes("down enter space right home space up enter end space");
    let expected = ["c", "c", "a", "c", "c"].map(|value| vec![SharedString::from(value)]);
    assert_eq!(*values.borrow(), expected);
}
