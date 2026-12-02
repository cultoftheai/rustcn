//! Window tests of `ButtonGroup`.

use gpui::{Pixels, TestAppContext, div, prelude::*, px};
use rustcn::{
    Button, ButtonGroup, ButtonGroupOrientation, ButtonGroupText, ButtonSize, ButtonVariant,
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, Input, Popover, Select, SelectTrigger,
};

use crate::support::{Log, click, measure, open_window, target};

fn outline(label: &'static str) -> Button {
    Button::new().variant(ButtonVariant::Outline).child(label)
}

fn width(cx: &mut TestAppContext, build: impl Fn() -> gpui::AnyElement + 'static) -> Pixels {
    measure(cx, build).width
}

#[gpui::test]
fn outline_buttons_share_one_border(cx: &mut TestAppContext) {
    let alone = width(cx, || outline("A").into_any_element());
    let group = width(cx, || {
        ButtonGroup::new()
            .child(outline("A"))
            .child(outline("A"))
            .into_any_element()
    });
    assert_eq!(group, alone * 2. - px(1.));
}

#[gpui::test]
fn vertical_group_stacks_children(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        let icon = || {
            Button::new()
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Icon)
        };
        ButtonGroup::new()
            .orientation(ButtonGroupOrientation::Vertical)
            .child(icon())
            .child(icon())
            .into_any_element()
    });
    assert_eq!((size.width, size.height), (px(32.), px(64.)));
}

#[gpui::test]
fn nested_groups_are_8px_apart(cx: &mut TestAppContext) {
    let alone = width(cx, || outline("A").into_any_element());
    let group = width(cx, || {
        ButtonGroup::new()
            .child(ButtonGroup::new().child(outline("A")))
            .child(ButtonGroup::new().child(outline("A")))
            .into_any_element()
    });
    assert_eq!(group, alone * 2. + px(8.));
}

#[gpui::test]
fn group_is_as_high_as_its_buttons(cx: &mut TestAppContext) {
    let group = |label: ButtonSize, icon: ButtonSize| {
        move || {
            ButtonGroup::new()
                .child(outline("Small").size(label))
                .child(Button::new().variant(ButtonVariant::Outline).size(icon))
                .into_any_element()
        }
    };
    let small = measure(cx, group(ButtonSize::Small, ButtonSize::IconSmall));
    assert_eq!(small.height, px(28.));
    let large = measure(cx, group(ButtonSize::Large, ButtonSize::IconLarge));
    assert_eq!(large.height, px(36.));
}

#[gpui::test]
fn text_stretches_to_the_group_height(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        ButtonGroup::new()
            .child(ButtonGroupText::new().child("Text"))
            .child(outline("Button").size(ButtonSize::Large))
            .into_any_element()
    });
    assert_eq!(size.height, px(36.));
}

#[gpui::test]
fn input_fills_the_space_left_in_a_wide_group(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div().debug_selector(|| "group".into()).child(
                    ButtonGroup::new()
                        .w(px(300.))
                        .child(Input::new())
                        .child(div().flex_none().child(target("button", outline("A")))),
                ),
            )
            .into_any_element()
    });
    let group = cx.debug_bounds("group").expect("group was not rendered");
    let button = cx.debug_bounds("button").expect("button was not rendered");
    assert_eq!(button.left() - group.left(), px(200.));
}

#[gpui::test]
fn select_trigger_joins_the_group(cx: &mut TestAppContext) {
    let select = || {
        Select::new()
            .id("select")
            .trigger(SelectTrigger::new().placeholder("Theme"))
    };
    let button = width(cx, || outline("A").into_any_element());
    let alone = width(cx, move || select().into_any_element());
    let group = width(cx, move || {
        ButtonGroup::new()
            .child(outline("A"))
            .child(select())
            .into_any_element()
    });
    assert_eq!(group, button + alone - px(1.));
}

#[gpui::test]
fn dropdown_trigger_joins_the_group(cx: &mut TestAppContext) {
    let alone = width(cx, || outline("A").into_any_element());
    let group = width(cx, || {
        ButtonGroup::new()
            .child(outline("A"))
            .child(DropdownMenu::new().trigger(outline("A")))
            .into_any_element()
    });
    assert_eq!(group, alone * 2. - px(1.));
}

#[gpui::test]
fn popover_trigger_joins_the_group(cx: &mut TestAppContext) {
    let alone = width(cx, || outline("A").into_any_element());
    let group = width(cx, || {
        ButtonGroup::new()
            .child(outline("A"))
            .child(Popover::new().trigger(outline("A")))
            .into_any_element()
    });
    assert_eq!(group, alone * 2. - px(1.));
}

#[gpui::test]
fn clicking_trigger_in_group_reports_open(cx: &mut TestAppContext) {
    let changes: Log<bool> = Log::default();
    let log = changes.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        ButtonGroup::new()
            .child(outline("A"))
            .child(
                DropdownMenu::new()
                    .on_open_change(move |open, _, _| log.borrow_mut().push(open))
                    .trigger(target("trigger", Button::new().child("Open")))
                    .child(DropdownMenuContent::new().child(DropdownMenuItem::new().child("Item"))),
            )
            .into_any_element()
    });
    click(cx, "trigger");
    assert_eq!(*changes.borrow(), vec![true]);
}
