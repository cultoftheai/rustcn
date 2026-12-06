//! Window tests of `ContextMenu`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    Bounds, Div, FocusHandle, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, div, point, prelude::*, px,
};
use rustcn::{
    Button, ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSide, ContextMenuSub,
    ContextMenuSubTrigger,
};

use crate::support::{Log, click, open_window, rerender, target};

/// A `height` high box that fills the width of its entry, found by `name`.
fn probe(name: &'static str, height: f32) -> Div {
    div()
        .debug_selector(move || name.into())
        .w_full()
        .h(px(height))
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect("element was not rendered")
}

/// The 320x180 area of the examples, found by "trigger".
fn area() -> Div {
    div()
        .debug_selector(|| "trigger".into())
        .w(px(320.))
        .h(px(180.))
}

/// A window with a menu below a 16px padding. The menu starts open when `open` is set and
/// then follows what it reports to `on_open_change`, which the log records.
fn menu_window(
    cx: &mut TestAppContext,
    open: bool,
    content: impl Fn() -> ContextMenuContent + 'static,
) -> (&mut VisualTestContext, Log<bool>) {
    let changes: Log<bool> = Log::default();
    let open = Rc::new(Cell::new(open));
    let log = changes.clone();
    let cx = open_window(cx, move |_, _| {
        let (log, flag) = (log.clone(), open.clone());
        div()
            .p_4()
            .child(
                ContextMenu::new()
                    .open(open.get())
                    .on_open_change(move |open, _, _| {
                        flag.set(open);
                        log.borrow_mut().push(open);
                    })
                    .trigger(area())
                    .child(content()),
            )
            .into_any_element()
    });
    rerender(cx);
    (cx, changes)
}

fn right_click(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_mouse_down(position, MouseButton::Right, Modifiers::none());
    rerender(cx);
    rerender(cx);
}

fn one_item() -> ContextMenuContent {
    ContextMenuContent::new().child(ContextMenuItem::new().child(probe("item", 20.)))
}

#[gpui::test]
fn right_click_reports_open(cx: &mut TestAppContext) {
    let (cx, changes) = menu_window(cx, false, one_item);
    let trigger = bounds(cx, "trigger");
    right_click(cx, trigger.center());
    assert_eq!(*changes.borrow(), vec![true]);
}

#[gpui::test]
fn left_click_does_not_open(cx: &mut TestAppContext) {
    let (cx, changes) = menu_window(cx, false, one_item);
    click(cx, "trigger");
    rerender(cx);
    assert!(changes.borrow().is_empty());
    assert!(cx.debug_bounds("item").is_none());
}

#[gpui::test]
fn closed_menu_renders_only_the_trigger(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, false, one_item);
    assert!(cx.debug_bounds("trigger").is_some());
    assert!(cx.debug_bounds("item").is_none());
}

#[gpui::test]
fn open_menu_renders_its_items(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, one_item);
    assert!(cx.debug_bounds("item").is_some());
}

#[gpui::test]
fn right_click_opens_the_menu_at_the_pointer(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, false, one_item);
    let pointer = bounds(cx, "trigger").origin + point(px(30.), px(20.));
    right_click(cx, pointer);
    assert_eq!(bounds(cx, "item").origin, pointer + point(px(10.), px(12.)));
}

#[gpui::test]
fn right_click_on_the_open_menu_trigger_moves_the_menu(cx: &mut TestAppContext) {
    let (cx, changes) = menu_window(cx, false, one_item);
    let origin = bounds(cx, "trigger").origin;
    right_click(cx, origin + point(px(30.), px(20.)));
    let pointer = origin + point(px(200.), px(100.));
    right_click(cx, pointer);
    assert_eq!(*changes.borrow(), vec![true]);
    assert_eq!(bounds(cx, "item").origin, pointer + point(px(10.), px(12.)));
}

#[gpui::test]
fn side_top_opens_the_menu_above_the_pointer(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, false, || {
        ContextMenuContent::new()
            .side(ContextMenuSide::Top)
            .child(ContextMenuItem::new().child(probe("item", 20.)))
    });
    let pointer = bounds(cx, "trigger").center();
    right_click(cx, pointer);
    let item = bounds(cx, "item");
    assert_eq!(item.bottom(), pointer.y - px(8.));
    assert_eq!(item.left(), pointer.x + px(14.));
}

#[gpui::test]
fn content_is_144px_wide_unless_the_user_sets_a_width(cx: &mut TestAppContext) {
    let (cx, _) = menu_window(cx, true, one_item);
    assert_eq!(bounds(cx, "item").size.width, px(144. - 8. - 12.));

    let (cx, _) = menu_window(cx, true, || one_item().w(px(192.)));
    assert_eq!(bounds(cx, "item").size.width, px(192. - 8. - 12.));
}

#[gpui::test]
fn menu_near_the_window_edge_is_shifted_inside(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(false));
    let flag = open.clone();
    let cx = open_window(cx, move |window, _| {
        let viewport = window.viewport_size();
        let flag = flag.clone();
        ContextMenu::new()
            .open(flag.get())
            .on_open_change(move |open, _, _| flag.set(open))
            .trigger(div().w(viewport.width).h(viewport.height))
            .child(one_item())
            .into_any_element()
    });
    rerender(cx);
    let viewport = cx.update(|window, _| window.viewport_size());
    right_click(
        cx,
        point(viewport.width - px(10.), viewport.height - px(10.)),
    );
    let item = bounds(cx, "item");
    assert!(
        item.right() <= viewport.width - px(5. + 4. + 6.),
        "{item:?}"
    );
    assert!(
        item.bottom() <= viewport.height - px(5. + 4. + 4.),
        "{item:?}"
    );
}

#[gpui::test]
fn right_click_outside_reports_close(cx: &mut TestAppContext) {
    let below: Log<()> = Log::default();
    let changes: Log<bool> = Log::default();
    let (below_log, change_log) = (below.clone(), changes.clone());
    let cx = open_window(cx, move |_, _| {
        let (below_log, change_log) = (below_log.clone(), change_log.clone());
        div()
            .flex()
            .gap_4()
            .child(
                ContextMenu::new()
                    .open(true)
                    .on_open_change(move |open, _, _| change_log.borrow_mut().push(open))
                    .trigger(target("trigger", "Right click here"))
                    .child(one_item()),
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
    click(cx, "below");
    assert!(below.borrow().is_empty());
    assert_eq!(*changes.borrow(), vec![false]);
    let outside = bounds(cx, "below").center();
    cx.simulate_mouse_down(outside, MouseButton::Right, Modifiers::none());
    assert_eq!(*changes.borrow(), vec![false, false]);
}

#[gpui::test]
fn escape_reports_close(cx: &mut TestAppContext) {
    let (cx, changes) = menu_window(cx, true, one_item);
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
                ContextMenu::new()
                    .open(open_flag.get())
                    .trigger(area())
                    .child(ContextMenuContent::new().child(ContextMenuItem::new().child("A"))),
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
fn clicking_item_calls_on_select_and_reports_close(cx: &mut TestAppContext) {
    let selects: Log<()> = Log::default();
    let log = selects.clone();
    let (cx, changes) = menu_window(cx, true, move || {
        let log = log.clone();
        ContextMenuContent::new().child(
            ContextMenuItem::new()
                .on_select(move |_, _| log.borrow_mut().push(()))
                .child(probe("item", 20.)),
        )
    });
    click(cx, "item");
    assert_eq!(selects.borrow().len(), 1);
    assert_eq!(*changes.borrow(), vec![false]);
}

/// The bounds of a sub trigger and of the first item of its hovered submenu, built by `sub`.
fn sub_item_bounds(
    cx: &mut TestAppContext,
    sub: impl Fn() -> ContextMenuSub + 'static,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let (cx, _) = menu_window(cx, true, move || {
        ContextMenuContent::new().child(
            sub()
                .trigger(ContextMenuSubTrigger::new().child(probe("sub", 20.)))
                .child(ContextMenuItem::new().child(probe("sub-item", 20.))),
        )
    });
    let trigger = bounds(cx, "sub");
    cx.simulate_mouse_move(trigger.center(), None, Modifiers::none());
    rerender(cx);
    rerender(cx);
    (trigger, bounds(cx, "sub-item"))
}

#[gpui::test]
fn submenu_is_144px_wide_unless_the_user_sets_a_width(cx: &mut TestAppContext) {
    let (trigger, item) = sub_item_bounds(cx, ContextMenuSub::new);
    assert!(
        item.left() > trigger.right(),
        "{item:?} is not right of {trigger:?}"
    );
    assert_eq!(item.top(), trigger.top() + px(8.));
    assert_eq!(item.size.width, px(144. - 8. - 12.));

    let (_, item) = sub_item_bounds(cx, || ContextMenuSub::new().w(px(176.)));
    assert_eq!(item.size.width, px(176. - 8. - 12.));
}

#[gpui::test]
fn arrow_keys_and_enter_select_an_item(cx: &mut TestAppContext) {
    let selects: Log<&'static str> = Log::default();
    let log = selects.clone();
    let (cx, _) = menu_window(cx, true, move || {
        let item = |name: &'static str| {
            let log = log.clone();
            ContextMenuItem::new()
                .id(name)
                .on_select(move |_, _| log.borrow_mut().push(name))
                .child(name)
        };
        ContextMenuContent::new()
            .child(item("A"))
            .child(item("B").disabled(true))
            .child(item("C"))
    });
    cx.simulate_keystrokes("down down enter");
    assert_eq!(*selects.borrow(), vec!["C"]);
}
