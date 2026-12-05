//! Window tests of `Command`.

use std::{cell::Cell, rc::Rc, time::Duration};

use gpui::{TestAppContext, VisualTestContext, div, prelude::*, px};
use rustcn::{
    Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator,
};

use crate::support::{Log, click, measure, open_window, rerender, target};

fn one_item_group() -> CommandGroup {
    CommandGroup::new().child(CommandItem::new().child("Calendar"))
}

fn height(cx: &mut TestAppContext, build: impl Fn() -> Command + 'static) -> gpui::Pixels {
    measure(cx, move || build().w(px(300.)).into_any_element()).height
}

#[gpui::test]
fn command_with_one_item_is_48px_high(cx: &mut TestAppContext) {
    let height = height(cx, || {
        Command::new().child(CommandList::new().child(one_item_group()))
    });
    assert_eq!(height, px(48.));
}

#[gpui::test]
fn command_with_only_an_input_is_44px_high(cx: &mut TestAppContext) {
    let height = height(cx, || Command::new().child(CommandInput::new()));
    assert_eq!(height, px(44.));
}

#[gpui::test]
fn group_heading_adds_28px(cx: &mut TestAppContext) {
    let height = height(cx, || {
        Command::new().child(CommandList::new().child(one_item_group().heading("Suggestions")))
    });
    assert_eq!(height, px(76.));
}

#[gpui::test]
fn separator_is_1px_high(cx: &mut TestAppContext) {
    let height = height(cx, || {
        Command::new().child(
            CommandList::new()
                .child(one_item_group())
                .child(CommandSeparator::new())
                .child(one_item_group()),
        )
    });
    assert_eq!(height, px(89.));
}

#[gpui::test]
fn empty_shows_only_without_matching_items(cx: &mut TestAppContext) {
    let alone = height(cx, || {
        Command::new()
            .child(CommandList::new().child(CommandEmpty::new().child("No results found.")))
    });
    assert_eq!(alone, px(76.));
    let with_items = height(cx, || {
        Command::new().child(
            CommandList::new()
                .child(CommandEmpty::new().child("No results found."))
                .child(one_item_group()),
        )
    });
    assert_eq!(with_items, px(48.));
}

#[gpui::test]
fn list_stops_growing_at_288px(cx: &mut TestAppContext) {
    let height =
        height(cx, || {
            Command::new().child(CommandList::new().child(CommandGroup::new().children(
                (0..20usize).map(|ix| CommandItem::new().id(("item", ix)).child("Item")),
            )))
        });
    assert_eq!(height, px(296.));
}

/// A window with a `CommandDialog` holding `items`, open while `open` is set. Each item logs
/// its name when selected; `on_close` clears `open`.
fn dialog_window<'a>(
    cx: &'a mut TestAppContext,
    open: Rc<Cell<bool>>,
    items: &'static [(&'static str, bool)],
) -> (&'a mut VisualTestContext, Log<&'static str>) {
    let selected: Log<&'static str> = Log::default();
    let log = selected.clone();
    let cx = open_window(cx, move |_, _| {
        let (log, close) = (log.clone(), open.clone());
        let group =
            CommandGroup::new().children(items.iter().enumerate().map(|(ix, (name, disabled))| {
                let log = log.clone();
                CommandItem::new()
                    .id(("item", ix))
                    .disabled(*disabled)
                    .on_select(move |_, _| log.borrow_mut().push(*name))
                    .child(*name)
            }));
        CommandDialog::new()
            .open(open.get())
            .on_close(move |_, _| close.set(false))
            .child(
                Command::new()
                    .child(CommandInput::new())
                    .child(CommandList::new().child(group)),
            )
            .into_any_element()
    });
    rerender(cx);
    (cx, selected)
}

const SUGGESTIONS: &[(&str, bool)] = &[
    ("Calendar", false),
    ("Search Emoji", false),
    ("Calculator", false),
];

#[gpui::test]
fn enter_selects_the_first_item_by_default(cx: &mut TestAppContext) {
    let (cx, selected) = dialog_window(cx, Rc::new(Cell::new(true)), SUGGESTIONS);
    cx.simulate_keystrokes("enter");
    assert_eq!(*selected.borrow(), vec!["Calendar"]);
}

#[gpui::test]
fn typing_filters_and_enter_selects_the_first_match(cx: &mut TestAppContext) {
    let (cx, selected) = dialog_window(cx, Rc::new(Cell::new(true)), SUGGESTIONS);
    cx.simulate_input("calc");
    rerender(cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(*selected.borrow(), vec!["Calculator"]);
}

#[gpui::test]
fn down_skips_disabled_items(cx: &mut TestAppContext) {
    let items: &[(&str, bool)] = &[("A", false), ("B", true), ("C", false)];
    let (cx, selected) = dialog_window(cx, Rc::new(Cell::new(true)), items);
    cx.simulate_keystrokes("down enter");
    cx.simulate_keystrokes("down enter");
    cx.simulate_keystrokes("up enter");
    assert_eq!(*selected.borrow(), vec!["C", "C", "A"]);
}

#[gpui::test]
fn escape_closes_the_dialog(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let (cx, _) = dialog_window(cx, open.clone(), SUGGESTIONS);
    cx.simulate_keystrokes("escape");
    assert!(!open.get());
}

#[gpui::test]
fn reopened_dialog_starts_with_an_empty_query(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let (cx, selected) = dialog_window(cx, open.clone(), SUGGESTIONS);
    cx.simulate_input("zzz");
    cx.simulate_keystrokes("escape");
    rerender(cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    rerender(cx);
    open.set(true);
    rerender(cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(*selected.borrow(), vec!["Calendar"]);
}

/// A 100x40 target with a command of one item, which lies under the center of the target.
fn clickable_command(cx: &mut TestAppContext, disabled: bool) -> (&mut VisualTestContext, Log<()>) {
    let selected: Log<()> = Log::default();
    let log = selected.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .child(target(
                "command",
                Command::new().child(
                    CommandList::new().child(
                        CommandGroup::new().child(
                            CommandItem::new()
                                .disabled(disabled)
                                .on_select(move |_, _| log.borrow_mut().push(()))
                                .child("Calendar"),
                        ),
                    ),
                ),
            ))
            .into_any_element()
    });
    (cx, selected)
}

#[gpui::test]
fn clicking_an_item_calls_on_select(cx: &mut TestAppContext) {
    let (cx, selected) = clickable_command(cx, false);
    click(cx, "command");
    assert_eq!(selected.borrow().len(), 1);
}

#[gpui::test]
fn disabled_item_ignores_clicks(cx: &mut TestAppContext) {
    let (cx, selected) = clickable_command(cx, true);
    click(cx, "command");
    assert!(selected.borrow().is_empty());
}

#[gpui::test]
fn command_in_a_taller_parent_is_as_high_as_its_content(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_h(px(288.))
                    .child(Command::new().w(px(300.)).child(CommandInput::new()).child(
                        CommandList::new().child(CommandEmpty::new().child("No results found.")),
                    ))
                    .child(div().debug_selector(|| "after".into()).size_1()),
            )
            .into_any_element()
    });
    let after = cx.debug_bounds("after").expect("probe was not rendered");
    assert_eq!(after.top(), px(44. + 68.));
}
