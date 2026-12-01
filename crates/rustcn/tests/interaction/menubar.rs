//! Window tests of `Menubar`.

use std::{cell::RefCell, collections::HashSet};

use gpui::{
    Bounds, Div, Modifiers, Pixels, TestAppContext, VisualTestContext, div, point, prelude::*, px,
};
use rustcn::{
    Menubar, MenubarCheckboxItem, MenubarContent, MenubarItem, MenubarLabel, MenubarMenu,
    MenubarRadioGroup, MenubarRadioItem, MenubarSub, MenubarSubTrigger,
};

use crate::support::{Log, click, open_window, rerender};

thread_local! {
    /// The probes laid out in the last frame.
    static PAINTED: RefCell<HashSet<&'static str>> = RefCell::default();
}

/// A `height` high box that fills the width of its entry, found by `name`. It records in
/// [`PAINTED`] that it was laid out.
fn probe(name: &'static str, height: f32) -> Div {
    div()
        .debug_selector(move || name.into())
        .w_full()
        .h(px(height))
        .on_children_prepainted(move |_, _, _| {
            PAINTED.with(|painted| painted.borrow_mut().insert(name));
        })
}

/// A 20px high trigger label, found by `name`.
fn label(name: &'static str) -> Div {
    div()
        .debug_selector(move || name.into())
        .w(px(30.))
        .h(px(20.))
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect("element was not rendered")
}

/// Whether the probe `name` is laid out in a new frame. The debug bounds of an element stay
/// after it is gone, so they cannot tell.
fn shown(cx: &mut VisualTestContext, name: &'static str) -> bool {
    PAINTED.with(|painted| painted.borrow_mut().clear());
    rerender(cx);
    PAINTED.with(|painted| painted.borrow().contains(name))
}

/// A window with a menubar, found by "bar", below a 16px padding, with the menus of `menus`.
fn bar_window(
    cx: &mut TestAppContext,
    menus: impl Fn() -> Vec<MenubarMenu> + 'static,
) -> &mut VisualTestContext {
    let cx = open_window(cx, move |_, _| {
        div()
            .p_4()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .debug_selector(|| "bar".into())
                    .flex()
                    .child(Menubar::new().id("bar").children(menus())),
            )
            .into_any_element()
    });
    rerender(cx);
    cx
}

/// A menu with the trigger label `name` and one 20px item probe `item`.
fn menu(name: &'static str, item: &'static str) -> MenubarMenu {
    MenubarMenu::new()
        .trigger(label(name))
        .child(MenubarContent::new().child(MenubarItem::new().child(probe(item, 20.))))
}

/// Three menus: "file", "edit" and "view", with the items "file-item", "edit-item" and
/// "view-item".
fn three_menus() -> Vec<MenubarMenu> {
    vec![
        menu("file", "file-item"),
        menu("edit", "edit-item"),
        menu("view", "view-item"),
    ]
}

fn open(cx: &mut VisualTestContext, trigger: &'static str) {
    click(cx, trigger);
    rerender(cx);
    rerender(cx);
}

fn hover(cx: &mut VisualTestContext, name: &'static str) {
    let center = bounds(cx, name).center();
    cx.simulate_mouse_move(center, None, Modifiers::none());
    rerender(cx);
    rerender(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    rerender(cx);
    rerender(cx);
}

#[gpui::test]
fn menubar_is_32px_high_with_24px_triggers(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    let bar = bounds(cx, "bar");
    let (file, edit) = (bounds(cx, "file"), bounds(cx, "edit"));
    assert_eq!(bar.size.height, px(32.));
    assert_eq!(file.origin, bar.origin + point(px(4. + 6.), px(4. + 2.)));
    assert_eq!(file.size.height + px(4.), px(24.));
    assert_eq!(edit.left(), file.right() + px(6. + 2. + 6.));
}

#[gpui::test]
fn clicking_a_trigger_opens_its_menu(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    assert!(!shown(cx, "file-item"));
    open(cx, "file");
    assert!(shown(cx, "file-item"));
    assert!(bounds(cx, "file-item").top() > bounds(cx, "file").bottom());
}

#[gpui::test]
fn clicking_the_open_trigger_closes_the_menu(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    open(cx, "file");
    open(cx, "file");
    assert!(!shown(cx, "file-item"));
}

#[gpui::test]
fn hovering_another_trigger_switches_the_open_menu(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    open(cx, "file");
    hover(cx, "edit");
    assert!(shown(cx, "edit-item"));
    assert!(!shown(cx, "file-item"));
}

#[gpui::test]
fn hovering_a_trigger_opens_nothing_while_closed(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    hover(cx, "file");
    hover(cx, "edit");
    assert!(!shown(cx, "file-item"));
    assert!(!shown(cx, "edit-item"));
}

#[gpui::test]
fn clicking_outside_closes_the_menu(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    open(cx, "file");
    cx.simulate_click(point(px(400.), px(300.)), Modifiers::none());
    rerender(cx);
    assert!(!shown(cx, "file-item"));
}

#[gpui::test]
fn escape_closes_the_menu(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    open(cx, "file");
    keys(cx, "escape");
    assert!(!shown(cx, "file-item"));
}

#[gpui::test]
fn content_opens_8px_below_the_trigger_and_4px_left_of_it(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    open(cx, "edit");
    let trigger = bounds(cx, "edit");
    let (trigger_left, trigger_bottom) = (trigger.left() - px(6.), trigger.bottom() + px(2.));
    let item = bounds(cx, "edit-item");
    assert_eq!(item.top(), trigger_bottom + px(8. + 4. + 4.));
    assert_eq!(item.left(), trigger_left - px(4.) + px(4. + 6.));
}

#[gpui::test]
fn content_is_144px_wide_unless_the_user_sets_a_width(cx: &mut TestAppContext) {
    let cx = bar_window(cx, three_menus);
    open(cx, "file");
    assert_eq!(bounds(cx, "file-item").size.width, px(144. - 8. - 12.));

    let cx = bar_window(cx, || {
        vec![
            MenubarMenu::new().trigger(label("file")).child(
                MenubarContent::new()
                    .w(px(192.))
                    .child(MenubarItem::new().child(probe("file-item", 20.))),
            ),
        ]
    });
    open(cx, "file");
    assert_eq!(bounds(cx, "file-item").size.width, px(192. - 8. - 12.));
}

#[gpui::test]
fn clicking_item_calls_on_select_and_closes_the_menu(cx: &mut TestAppContext) {
    let selects: Log<()> = Log::default();
    let log = selects.clone();
    let cx = bar_window(cx, move || {
        let log = log.clone();
        vec![
            MenubarMenu::new().trigger(label("file")).child(
                MenubarContent::new().child(
                    MenubarItem::new()
                        .on_select(move |_, _| log.borrow_mut().push(()))
                        .child(probe("item", 20.)),
                ),
            ),
        ]
    });
    open(cx, "file");
    click(cx, "item");
    rerender(cx);
    assert_eq!(selects.borrow().len(), 1);
    assert!(!shown(cx, "item"));
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let selects: Log<()> = Log::default();
    let log = selects.clone();
    let cx = bar_window(cx, move || {
        let log = log.clone();
        vec![
            MenubarMenu::new().trigger(label("file")).child(
                MenubarContent::new().child(
                    MenubarItem::new()
                        .disabled(true)
                        .on_select(move |_, _| log.borrow_mut().push(()))
                        .child(probe("item", 20.)),
                ),
            ),
        ]
    });
    open(cx, "file");
    click(cx, "item");
    rerender(cx);
    assert!(selects.borrow().is_empty());
    assert!(shown(cx, "item"));
}

#[gpui::test]
fn checkbox_item_reports_the_opposite_value_and_stays_open(cx: &mut TestAppContext) {
    let changes: Log<bool> = Log::default();
    let log = changes.clone();
    let cx = bar_window(cx, move || {
        let log = log.clone();
        vec![
            MenubarMenu::new().trigger(label("view")).child(
                MenubarContent::new().child(
                    MenubarCheckboxItem::new()
                        .checked(true)
                        .on_change(move |checked, _, _| log.borrow_mut().push(checked))
                        .child(probe("item", 20.)),
                ),
            ),
        ]
    });
    open(cx, "view");
    click(cx, "item");
    rerender(cx);
    assert_eq!(*changes.borrow(), vec![false]);
    assert!(shown(cx, "item"));
}

#[gpui::test]
fn checkbox_item_leaves_28px_for_the_check_at_its_start(cx: &mut TestAppContext) {
    let cx = bar_window(cx, || {
        vec![
            MenubarMenu::new().trigger(label("view")).child(
                MenubarContent::new()
                    .w(px(192.))
                    .child(MenubarLabel::new().p_0().child(probe("panel", 0.)))
                    .child(
                        MenubarCheckboxItem::new()
                            .checked(true)
                            .child(probe("item", 20.)),
                    ),
            ),
        ]
    });
    open(cx, "view");
    let panel = bounds(cx, "panel");
    let (panel_left, panel_right) = (panel.left() - px(4.), panel.right() + px(4.));
    let item = bounds(cx, "item");
    assert_eq!(item.left(), panel_left + px(4. + 28.));
    assert_eq!(item.right(), panel_right - px(4. + 6.));
}

#[gpui::test]
fn radio_item_reports_its_value(cx: &mut TestAppContext) {
    let values: Log<String> = Log::default();
    let log = values.clone();
    let cx = bar_window(cx, move || {
        let log = log.clone();
        vec![
            MenubarMenu::new().trigger(label("profiles")).child(
                MenubarContent::new().child(
                    MenubarRadioGroup::new()
                        .value("benoit")
                        .on_change(move |value, _, _| log.borrow_mut().push(value.to_string()))
                        .child(
                            MenubarRadioItem::new()
                                .value("andy")
                                .child(probe("andy", 20.)),
                        )
                        .child(
                            MenubarRadioItem::new()
                                .value("benoit")
                                .child(probe("benoit", 20.)),
                        ),
                ),
            ),
        ]
    });
    open(cx, "profiles");
    click(cx, "benoit");
    click(cx, "andy");
    assert_eq!(*values.borrow(), vec!["andy".to_string()]);
}

#[gpui::test]
fn menubar_label_has_20px_lines(cx: &mut TestAppContext) {
    let cx = bar_window(cx, || {
        vec![
            MenubarMenu::new().trigger(label("file")).child(
                MenubarContent::new().child(
                    MenubarLabel::new()
                        .child(div().debug_selector(|| "label".into()).child("Profiles")),
                ),
            ),
        ]
    });
    open(cx, "file");
    assert_eq!(bounds(cx, "label").size.height, px(20.));
}

#[gpui::test]
fn submenu_opens_right_of_its_trigger_and_is_128px_wide(cx: &mut TestAppContext) {
    let cx = bar_window(cx, || {
        vec![
            MenubarMenu::new().trigger(label("file")).child(
                MenubarContent::new().child(
                    MenubarSub::new()
                        .trigger(MenubarSubTrigger::new().child(probe("sub", 20.)))
                        .child(MenubarItem::new().child(probe("sub-item", 20.))),
                ),
            ),
        ]
    });
    open(cx, "file");
    hover(cx, "sub");
    let (trigger, item) = (bounds(cx, "sub"), bounds(cx, "sub-item"));
    assert!(
        item.left() > trigger.right(),
        "{item:?} is not right of {trigger:?}"
    );
    assert_eq!(item.top(), trigger.top() - px(4.) - px(3.) + px(4. + 4.));
    assert_eq!(item.size.width, px(128. - 8. - 12.));
}

/// An item named `name` that logs its name when selected, with a 20px probe of that name.
fn logged_item(name: &'static str, log: &Log<&'static str>) -> MenubarItem {
    let log = log.clone();
    MenubarItem::new()
        .id(name)
        .on_select(move |_, _| log.borrow_mut().push(name))
        .child(probe(name, 20.))
}

/// A menu with the trigger label `name`, the items `a` and `b`, and a sub trigger `s`
/// whose submenu holds the item `t`.
fn keyboard_menu(
    name: &'static str,
    [a, b, s, t]: [&'static str; 4],
    log: &Log<&'static str>,
) -> MenubarMenu {
    MenubarMenu::new().trigger(label(name)).child(
        MenubarContent::new()
            .child(logged_item(a, log))
            .child(logged_item(b, log))
            .child(
                MenubarSub::new()
                    .trigger(MenubarSubTrigger::new().child(probe(s, 20.)))
                    .child(logged_item(t, log)),
            ),
    )
}

/// The menus "file" and "edit" of [`keyboard_menu`]; selected items are logged.
fn keyboard_window(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log<&'static str>) {
    let selects: Log<&'static str> = Log::default();
    let log = selects.clone();
    let cx = bar_window(cx, move || {
        vec![
            keyboard_menu("file", ["file-A", "file-B", "file-S", "file-T"], &log),
            keyboard_menu("edit", ["edit-A", "edit-B", "edit-S", "edit-T"], &log),
        ]
    });
    (cx, selects)
}

#[gpui::test]
fn arrow_keys_and_enter_select_an_item(cx: &mut TestAppContext) {
    let (cx, selects) = keyboard_window(cx);
    open(cx, "file");
    keys(cx, "down down enter");
    assert_eq!(*selects.borrow(), vec!["file-B"]);
    assert!(!shown(cx, "file-A"));
}

#[gpui::test]
fn right_arrow_opens_the_next_menu_and_wraps(cx: &mut TestAppContext) {
    let (cx, _) = keyboard_window(cx);
    open(cx, "file");
    keys(cx, "down right");
    assert!(shown(cx, "edit-A"));
    assert!(!shown(cx, "file-A"));
    keys(cx, "right");
    assert!(shown(cx, "file-A"));
    assert!(!shown(cx, "edit-A"));
}

#[gpui::test]
fn left_arrow_opens_the_previous_menu_and_wraps(cx: &mut TestAppContext) {
    let (cx, _) = keyboard_window(cx);
    open(cx, "file");
    keys(cx, "left");
    assert!(shown(cx, "edit-A"));
    keys(cx, "left");
    assert!(shown(cx, "file-A"));
}

#[gpui::test]
fn right_arrow_keeps_the_menu_while_a_hovered_submenu_is_open(cx: &mut TestAppContext) {
    let (cx, _) = keyboard_window(cx);
    open(cx, "file");
    hover(cx, "file-S");
    assert!(shown(cx, "file-T"));
    keys(cx, "right");
    assert!(shown(cx, "file-T"));
    assert!(!shown(cx, "edit-A"));
}

#[gpui::test]
fn right_arrow_on_a_sub_trigger_opens_its_submenu(cx: &mut TestAppContext) {
    let (cx, selects) = keyboard_window(cx);
    open(cx, "file");
    keys(cx, "up right enter");
    assert_eq!(*selects.borrow(), vec!["file-T"]);
}

#[gpui::test]
fn arrow_keys_select_items_after_switching_to_the_previous_menu(cx: &mut TestAppContext) {
    let (cx, selects) = keyboard_window(cx);
    open(cx, "edit");
    keys(cx, "left");
    keys(cx, "down enter");
    assert_eq!(*selects.borrow(), vec!["file-A"]);
}
