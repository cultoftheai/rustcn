//! Window tests of `DropdownMenu`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    Div, FocusHandle, Modifiers, SharedString, TestAppContext, VisualTestContext, div, prelude::*,
    px,
};
use rustcn::{
    Button, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSub, DropdownMenuSubTrigger,
};

use crate::support::{Log, click, open_window, rerender, target};

/// A `height` high box that fills the width of its entry, found by `name`.
fn probe(name: &'static str, height: f32) -> Div {
    div()
        .debug_selector(move || name.into())
        .w_full()
        .h(px(height))
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(name).expect("element was not rendered")
}

/// A window with a menu that is open when `open` is set, below a 16px padding. The log
/// records what the menu reports to `on_open_change`.
fn menu_window(
    cx: &mut TestAppContext,
    open: bool,
    content: impl Fn() -> DropdownMenuContent + 'static,
) -> (&mut VisualTestContext, Log<bool>) {
    let changes: Log<bool> = Log::default();
    let log = changes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .p_4()
            .child(
                DropdownMenu::new()
                    .open(open)
                    .on_open_change(move |open, _, _| log.borrow_mut().push(open))
                    .trigger(target("trigger", Button::new().child("Open")))
                    .child(content()),
            )
            .into_any_element()
    });
    rerender(cx);
    (cx, changes)
}

#[gpui::test]
fn clicking_trigger_reports_open(cx: &mut TestAppContext) {
    let (cx, changes) = menu_window(cx, false, || {
        DropdownMenuContent::new().child(DropdownMenuItem::new().child("Profile"))
    });
    click(cx, "trigger");
    assert_eq!(*changes.borrow(), vec![true]);
}

#[gpui::test]
fn closed_menu_renders_only_the_trigger(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, false, || {
        DropdownMenuContent::new().child(DropdownMenuItem::new().child(probe("item", 20.)))
    });
    assert!(cx.debug_bounds("trigger").is_some());
    assert!(cx.debug_bounds("item").is_none());
}

#[gpui::test]
fn open_menu_renders_its_items(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new().child(DropdownMenuItem::new().child(probe("item", 20.)))
    });
    assert!(cx.debug_bounds("item").is_some());
}

fn item_width(cx: &mut TestAppContext, trigger_width: f32) -> gpui::Pixels {
    let cx = open_window(cx, move |_, _| {
        DropdownMenu::new()
            .open(true)
            .trigger(div().w(px(trigger_width)).h(px(32.)))
            .child(
                DropdownMenuContent::new().child(DropdownMenuItem::new().child(probe("item", 20.))),
            )
            .into_any_element()
    });
    rerender(cx);
    bounds(cx, "item").size.width
}

#[gpui::test]
fn content_follows_trigger_width_with_a_128px_minimum(cx: &mut TestAppContext) {
    assert_eq!(item_width(cx, 200.), px(200. - 8. - 12.));
    assert_eq!(item_width(cx, 50.), px(128. - 8. - 12.));
}

#[gpui::test]
fn content_opens_4px_below_the_trigger(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new().child(DropdownMenuItem::new().child(probe("item", 20.)))
    });
    let trigger = bounds(cx, "trigger");
    let item = bounds(cx, "item");
    assert_eq!(item.origin.y, trigger.bottom() + px(12.));
    assert_eq!(item.origin.x, trigger.left() + px(10.));
}

#[gpui::test]
fn clicking_outside_reports_close_and_blocks_the_page(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let changes: Log<bool> = Log::default();
    let (below_log, change_log) = (below.clone(), changes.clone());
    let cx = open_window(cx, move |_, _| {
        let (below_log, change_log) = (below_log.clone(), change_log.clone());
        div()
            .flex()
            .gap_4()
            .child(
                DropdownMenu::new()
                    .open(true)
                    .on_open_change(move |open, _, _| change_log.borrow_mut().push(open))
                    .trigger(target("trigger", "Open"))
                    .child(
                        DropdownMenuContent::new()
                            .child(DropdownMenuLabel::new().child(probe("label", 16.))),
                    ),
            )
            .child(target(
                "below",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| below_log.borrow_mut().push(())),
            ))
            .into_any_element()
    });
    rerender(cx);
    click(cx, "label");
    assert!(changes.borrow().is_empty());
    click(cx, "below");
    assert!(below.borrow().is_empty());
    assert_eq!(*changes.borrow(), vec![false]);
}

#[gpui::test]
fn escape_reports_close(cx: &mut TestAppContext) {
    let (cx, changes) = menu_window(cx, true, || {
        DropdownMenuContent::new().child(DropdownMenuItem::new().child("Profile"))
    });
    cx.simulate_keystrokes("escape");
    assert_eq!(*changes.borrow(), vec![false]);
}

#[gpui::test]
fn closing_menu_restores_previous_focus(cx: &mut TestAppContext) {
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
                DropdownMenu::new()
                    .open(open_flag.get())
                    .trigger("Open")
                    .child(DropdownMenuContent::new().child(DropdownMenuItem::new().child("A"))),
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

#[gpui::test]
fn item_is_28px_high(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new()
            .child(DropdownMenuItem::new().child(probe("a", 20.)))
            .child(DropdownMenuItem::new().child(probe("b", 20.)))
    });
    assert_eq!(bounds(cx, "b").origin.y - bounds(cx, "a").origin.y, px(28.));
}

#[gpui::test]
fn clicking_item_calls_on_select_and_reports_close(cx: &mut TestAppContext) {
    let selects: Log<()> = Log::default();
    let log = selects.clone();
    let (cx, changes) = menu_window(cx, true, move || {
        let log = log.clone();
        DropdownMenuContent::new().child(
            DropdownMenuItem::new()
                .on_select(move |_, _| log.borrow_mut().push(()))
                .child(probe("item", 20.)),
        )
    });
    click(cx, "item");
    assert_eq!(selects.borrow().len(), 1);
    assert_eq!(*changes.borrow(), vec![false]);
}

#[gpui::test]
fn disabled_entries_ignore_clicks(cx: &mut TestAppContext) {
    let selects: Log<()> = Log::default();
    let checks: Log<bool> = Log::default();
    let (select_log, check_log) = (selects.clone(), checks.clone());
    let (cx, changes) = menu_window(cx, true, move || {
        let (select_log, check_log) = (select_log.clone(), check_log.clone());
        DropdownMenuContent::new()
            .child(
                DropdownMenuItem::new()
                    .disabled(true)
                    .on_select(move |_, _| select_log.borrow_mut().push(()))
                    .child(probe("item", 20.)),
            )
            .child(
                DropdownMenuCheckboxItem::new()
                    .disabled(true)
                    .on_change(move |checked, _, _| check_log.borrow_mut().push(checked))
                    .child(probe("checkbox", 20.)),
            )
    });
    click(cx, "item");
    click(cx, "checkbox");
    assert!(selects.borrow().is_empty());
    assert!(checks.borrow().is_empty());
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn inset_item_indents_its_children_28px(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new()
            .child(DropdownMenuItem::new().child(probe("plain", 20.)))
            .child(
                DropdownMenuItem::new()
                    .inset(true)
                    .child(probe("inset", 20.)),
            )
    });
    assert_eq!(
        bounds(cx, "inset").origin.x - bounds(cx, "plain").origin.x,
        px(22.)
    );
}

#[gpui::test]
fn label_is_24px_high(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new()
            .child(DropdownMenuLabel::new().child(probe("label", 16.)))
            .child(DropdownMenuItem::new().child(probe("item", 20.)))
    });
    assert_eq!(
        bounds(cx, "item").origin.y - bounds(cx, "label").origin.y,
        px(24.)
    );
}

#[gpui::test]
fn separator_adds_9px_between_items(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new()
            .child(DropdownMenuItem::new().child(probe("a", 20.)))
            .child(DropdownMenuSeparator::new())
            .child(DropdownMenuItem::new().child(probe("b", 20.)))
    });
    assert_eq!(bounds(cx, "b").origin.y - bounds(cx, "a").origin.y, px(37.));
}

#[gpui::test]
fn clicking_checkbox_item_reports_new_checked_and_stays_open(cx: &mut TestAppContext) {
    let checks: Log<bool> = Log::default();
    let log = checks.clone();
    let (cx, changes) = menu_window(cx, true, move || {
        let log = log.clone();
        DropdownMenuContent::new().child(
            DropdownMenuCheckboxItem::new()
                .checked(false)
                .on_change(move |checked, _, _| log.borrow_mut().push(checked))
                .child(probe("checkbox", 20.)),
        )
    });
    click(cx, "checkbox");
    assert_eq!(*checks.borrow(), vec![true]);
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn clicking_radio_item_reports_its_value(cx: &mut TestAppContext) {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let (cx, changes) = menu_window(cx, true, move || {
        let log = log.clone();
        DropdownMenuContent::new().child(
            DropdownMenuRadioGroup::new()
                .value("a")
                .on_change(move |value, _, _| log.borrow_mut().push(value))
                .child(
                    DropdownMenuRadioItem::new()
                        .value("a")
                        .child(probe("a", 20.)),
                )
                .child(
                    DropdownMenuRadioItem::new()
                        .value("b")
                        .child(probe("b", 20.)),
                ),
        )
    });
    click(cx, "b");
    click(cx, "a");
    assert_eq!(*values.borrow(), vec![SharedString::from("b")]);
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn radio_item_with_close_on_click_reports_close(cx: &mut TestAppContext) {
    let values: Log<SharedString> = Log::default();
    let log = values.clone();
    let (cx, changes) = menu_window(cx, true, move || {
        let log = log.clone();
        DropdownMenuContent::new().child(
            DropdownMenuRadioGroup::new()
                .value("a")
                .on_change(move |value, _, _| log.borrow_mut().push(value))
                .child(
                    DropdownMenuRadioItem::new()
                        .value("a")
                        .close_on_click(true)
                        .child(probe("a", 20.)),
                )
                .child(
                    DropdownMenuRadioItem::new()
                        .value("b")
                        .close_on_click(true)
                        .child(probe("b", 20.)),
                ),
        )
    });
    click(cx, "b");
    assert_eq!(*values.borrow(), vec![SharedString::from("b")]);
    assert_eq!(*changes.borrow(), vec![false]);
    click(cx, "a");
    assert_eq!(*values.borrow(), vec![SharedString::from("b")]);
    assert_eq!(*changes.borrow(), vec![false, false]);
}

#[gpui::test]
fn hovering_sub_trigger_opens_submenu_to_its_right(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new().child(
            DropdownMenuSub::new()
                .trigger(DropdownMenuSubTrigger::new().child(probe("sub", 20.)))
                .child(DropdownMenuItem::new().child(probe("sub-item", 20.))),
        )
    });
    assert!(cx.debug_bounds("sub-item").is_none());
    let sub = bounds(cx, "sub");
    cx.simulate_mouse_move(sub.center(), None, Modifiers::none());
    rerender(cx);
    rerender(cx);
    let item = bounds(cx, "sub-item");
    assert!(
        item.left() > sub.right(),
        "{item:?} is not right of {sub:?}"
    );
}

#[gpui::test]
fn arrow_keys_and_enter_select_an_item(cx: &mut TestAppContext) {
    let selects: Log<&'static str> = Log::default();
    let log = selects.clone();
    let (cx, _) = menu_window(cx, true, move || {
        let item = |name: &'static str| {
            let log = log.clone();
            DropdownMenuItem::new()
                .id(name)
                .on_select(move |_, _| log.borrow_mut().push(name))
                .child(name)
        };
        DropdownMenuContent::new()
            .child(item("A"))
            .child(item("B").disabled(true))
            .child(item("C"))
    });
    cx.simulate_keystrokes("down down enter");
    assert_eq!(*selects.borrow(), vec!["C"]);
}

#[gpui::test]
fn shortcut_keeps_the_gap_after_an_icon(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, || {
        DropdownMenuContent::new().child(
            DropdownMenuItem::new()
                .shortcut("⌘N")
                .child(div().debug_selector(|| "icon".into()).size(px(16.)))
                .child(probe("text", 20.).w(px(40.))),
        )
    });
    let icon = bounds(cx, "icon");
    assert_eq!(bounds(cx, "text").origin.x, icon.right() + px(6.));
}

/// A window with a closed menu whose trigger is a bare button, opened by clicking it.
fn button_menu_window(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let open = Rc::new(Cell::new(false));
    let cx = open_window(cx, move |_, _| {
        let flag = open.clone();
        div()
            .p_4()
            .child(
                DropdownMenu::new()
                    .open(open.get())
                    .on_open_change(move |open, _, _| flag.set(open))
                    .trigger(Button::new().child(probe("trigger", 20.).w(px(40.))))
                    .child(
                        DropdownMenuContent::new()
                            .child(DropdownMenuItem::new().child(probe("a", 20.)))
                            .child(DropdownMenuItem::new().child(probe("b", 20.))),
                    ),
            )
            .into_any_element()
    });
    rerender(cx);
    cx
}

#[gpui::test]
fn panel_opens_where_it_stays_when_an_item_is_hovered(cx: &mut TestAppContext) {
    let cx = button_menu_window(cx);
    click(cx, "trigger");
    let mut drawn = vec![cx.debug_bounds("a")];
    rerender(cx);
    drawn.push(cx.debug_bounds("a"));
    let item = bounds(cx, "b");
    cx.simulate_mouse_move(item.center(), None, Modifiers::none());
    let hovered = bounds(cx, "a");
    assert!(
        drawn.iter().flatten().all(|drawn| *drawn == hovered),
        "drawn at {drawn:?}, then at {hovered:?} on hover"
    );
}
