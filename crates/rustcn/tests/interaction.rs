//! Interaction tests driving components through a GPUI test window.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    Context, Entity, FocusHandle, Focusable, IntoElement, Modifiers, Render, SharedString,
    StyledText, TestAppContext, VisualTestContext, Window, canvas, div, prelude::*, px, size,
};
use rustcn::{
    Accordion, AccordionItem, Alert, AlertDialog, AlertDialogMedia, AlertDialogSize, Button,
    ButtonSize, Checkbox, Dialog, Icon, IconName, Input, InputEvent, InputState,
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

#[gpui::test]
fn icon_is_16px_unless_sized(cx: &mut TestAppContext) {
    let default = measure(cx, || Icon::new(IconName::Info).into_any_element());
    let sized = measure(cx, || Icon::new(IconName::Info).size_6().into_any_element());
    assert_eq!(default, size(px(16.), px(16.)));
    assert_eq!(sized, size(px(24.), px(24.)));
}

#[gpui::test]
fn alert_icon_sits_left_of_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Alert::new()
            .icon(
                div()
                    .debug_selector(|| "icon".into())
                    .child(Icon::new(IconName::Info)),
            )
            .title(div().debug_selector(|| "title".into()).child("Heads up!"))
            .into_any_element()
    });
    let icon = cx.debug_bounds("icon").expect("icon was not rendered");
    let title = cx.debug_bounds("title").expect("title was not rendered");
    assert_eq!(title.origin.x, icon.origin.x + icon.size.width + px(8.));
}

#[gpui::test]
fn small_button_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Button::new()
            .size(ButtonSize::Small)
            .child("Go")
            .into_any_element()
    });
    assert_eq!(size.height, px(28.));
}

#[gpui::test]
fn icon_button_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Button::new()
            .size(ButtonSize::Icon)
            .child(Icon::new(IconName::ArrowUp))
            .into_any_element()
    });
    assert_eq!(measured, size(px(32.), px(32.)));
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

fn rerender(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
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
