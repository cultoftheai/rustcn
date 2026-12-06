//! Window tests of `InputGroup`.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, Bounds, Entity, Focusable, Pixels, TestAppContext, VisualTestContext, div,
    prelude::*, px,
};
use rustcn::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, Icon, IconName, InputGroup, InputGroupAddon,
    InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize, InputGroupInput, InputGroupText,
    InputGroupTextarea, InputState, TextareaEvent, TextareaState,
};

use crate::support::{Log, click, measure, open_window};

/// A window with `build()` inside a 300px wide box `"group"`.
fn group_window(
    cx: &mut TestAppContext,
    build: impl Fn() -> AnyElement + 'static,
) -> &mut VisualTestContext {
    open_window(cx, move |_, _| {
        div()
            .w(px(300.))
            .child(div().debug_selector(|| "group".into()).child(build()))
            .into_any_element()
    })
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("element was not rendered")
}

fn selected(selector: &'static str, element: impl IntoElement) -> impl IntoElement {
    div().debug_selector(move || selector.into()).child(element)
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.read(cx).focus_handle(cx).is_focused(window))
}

fn usd_group(align: InputGroupAddonAlign, border_top: bool) -> AnyElement {
    let addon = InputGroupAddon::new().align(align);
    let addon = if border_top {
        addon.border_t_1()
    } else {
        addon
    };
    InputGroup::new()
        .child(InputGroupInput::new())
        .child(addon.child(InputGroupText::new().child("USD")))
        .into_any_element()
}

#[gpui::test]
fn input_group_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        InputGroup::new()
            .child(InputGroupInput::new())
            .child(InputGroupAddon::new().child(Icon::new(IconName::Search)))
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn textarea_group_is_66px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        InputGroup::new()
            .child(InputGroupTextarea::new())
            .into_any_element()
    });
    assert_eq!(size.height, px(66.));
}

#[gpui::test]
fn block_addons_stack_with_the_input(cx: &mut TestAppContext) {
    let end = measure(cx, || usd_group(InputGroupAddonAlign::BlockEnd, false));
    assert_eq!(end.height, px(68.));
    let start = measure(cx, || usd_group(InputGroupAddonAlign::BlockStart, false));
    assert_eq!(start.height, px(68.));
}

/// A textarea group with a block end addon holding a button `"plus"` and a button `"send"`
/// pushed to the right with `ml_auto`, in a box `"group"`.
fn prompt_group() -> AnyElement {
    div()
        .debug_selector(|| "group".into())
        .child(
            InputGroup::new()
                .child(InputGroupTextarea::new().placeholder("Ask"))
                .child(
                    InputGroupAddon::new()
                        .align(InputGroupAddonAlign::BlockEnd)
                        .child(selected("plus", InputGroupButton::new().child("+")))
                        .child(
                            div()
                                .debug_selector(|| "send".into())
                                .ml_auto()
                                .child(InputGroupButton::new().child("Send")),
                        ),
                ),
        )
        .into_any_element()
}

#[gpui::test]
fn block_end_addon_of_a_textarea_spans_the_group(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(800.))
            .min_h(px(288.))
            .p_10()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .child(div().p_8().pt_0().child(prompt_group())),
            )
            .into_any_element()
    });
    let (group, plus, send) = (bounds(cx, "group"), bounds(cx, "plus"), bounds(cx, "send"));
    assert_eq!(group.size.width, px(656.));
    assert!(
        plus.left() - group.left() < px(16.),
        "{plus:?} in {group:?}"
    );
    assert!(
        group.right() - send.right() < px(24.),
        "{send:?} in {group:?}"
    );
}

#[gpui::test]
fn bordered_block_end_addon_gets_8px_top_padding(cx: &mut TestAppContext) {
    let size = measure(cx, || usd_group(InputGroupAddonAlign::BlockEnd, true));
    assert_eq!(size.height, px(71.));
}

#[gpui::test]
fn inline_start_icon_is_9px_from_the_group_edge(cx: &mut TestAppContext) {
    let cx = group_window(cx, || {
        InputGroup::new()
            .child(InputGroupInput::new())
            .child(InputGroupAddon::new().child(selected("icon", Icon::new(IconName::Search))))
            .into_any_element()
    });
    let (group, icon) = (bounds(cx, "group"), bounds(cx, "icon"));
    assert_eq!(icon.left() - group.left(), px(9.));
}

#[gpui::test]
fn inline_end_button_sits_4p2px_from_the_group_edge(cx: &mut TestAppContext) {
    let cx = group_window(cx, || {
        InputGroup::new()
            .child(InputGroupInput::new())
            .child(
                InputGroupAddon::new()
                    .align(InputGroupAddonAlign::InlineEnd)
                    .child(selected("button", InputGroupButton::new().child("Go"))),
            )
            .into_any_element()
    });
    let (group, button) = (bounds(cx, "group"), bounds(cx, "button"));
    let gap = group.right() - button.right();
    assert!((gap - px(4.2)).abs() < px(0.5), "{gap:?}");
}

#[gpui::test]
fn input_group_button_sizes(cx: &mut TestAppContext) {
    let cases = [
        (InputGroupButtonSize::ExtraSmall, None, px(24.)),
        (InputGroupButtonSize::Small, None, px(32.)),
        (InputGroupButtonSize::IconExtraSmall, Some(px(24.)), px(24.)),
        (InputGroupButtonSize::IconSmall, Some(px(32.)), px(32.)),
    ];
    for (size, width, height) in cases {
        let measured = measure(cx, move || {
            let button = InputGroupButton::new().size(size);
            if width.is_some() {
                button.child(Icon::new(IconName::Copy)).into_any_element()
            } else {
                button.child("Go").into_any_element()
            }
        });
        assert_eq!(measured.height, height, "{size:?}");
        if let Some(width) = width {
            assert_eq!(measured.width, width, "{size:?}");
        }
    }
}

#[gpui::test]
fn group_input_edits_the_state_passed_to_it(cx: &mut TestAppContext) {
    let state = cx.new(InputState::new);
    let input = state.clone();
    let cx = group_window(cx, move || {
        InputGroup::new()
            .child(InputGroupInput::new().state(&input))
            .into_any_element()
    });
    cx.update(|window, cx| window.focus(&state.read(cx).focus_handle(cx)));
    cx.simulate_input("abc");
    assert_eq!(cx.update(|_, cx| state.read(cx).text().to_string()), "abc");
}

#[gpui::test]
fn group_textarea_enter_emits_submit(cx: &mut TestAppContext) {
    let state = cx.new(TextareaState::new);
    let textarea = state.clone();
    let cx = group_window(cx, move || {
        InputGroup::new()
            .child(
                InputGroupTextarea::new()
                    .state(&textarea)
                    .submit_on_enter(true),
            )
            .into_any_element()
    });
    let events: Log<TextareaEvent> = Log::default();
    let log = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &TextareaEvent, _| {
            log.borrow_mut().push(*event)
        })
        .detach()
    });
    click(cx, "group");
    cx.simulate_input("hi");
    cx.simulate_keystrokes("enter");
    assert_eq!(cx.update(|_, cx| state.read(cx).text().to_string()), "hi");
    assert_eq!(events.borrow().last(), Some(&TextareaEvent::Submit));
}

/// A group with the input of `state`, an addon `"addon"` and a button `"button"` in an
/// end addon whose clicks add to `clicks`.
fn addon_window<'a>(
    cx: &'a mut TestAppContext,
    state: &Entity<InputState>,
    disabled: bool,
    clicks: &Rc<Cell<usize>>,
) -> &'a mut VisualTestContext {
    let (state, clicks) = (state.clone(), clicks.clone());
    group_window(cx, move || {
        let clicks = clicks.clone();
        InputGroup::new()
            .child(InputGroupInput::new().state(&state).disabled(disabled))
            .child(
                InputGroupAddon::new().child(selected("addon", InputGroupText::new().child("$"))),
            )
            .child(
                InputGroupAddon::new()
                    .align(InputGroupAddonAlign::InlineEnd)
                    .child(selected(
                        "button",
                        InputGroupButton::new()
                            .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                            .child("Go"),
                    )),
            )
            .into_any_element()
    })
}

#[gpui::test]
fn clicking_an_addon_focuses_the_input(cx: &mut TestAppContext) {
    let state = cx.new(InputState::new);
    let clicks = Rc::new(Cell::new(0));
    let cx = addon_window(cx, &state, false, &clicks);
    click(cx, "addon");
    assert!(is_focused(cx, &state));
}

#[gpui::test]
fn clicking_an_addon_button_keeps_the_input_unfocused(cx: &mut TestAppContext) {
    let state = cx.new(InputState::new);
    let clicks = Rc::new(Cell::new(0));
    let cx = addon_window(cx, &state, false, &clicks);
    click(cx, "button");
    assert_eq!(clicks.get(), 1);
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn clicking_an_addon_of_a_disabled_group_does_nothing(cx: &mut TestAppContext) {
    let state = cx.new(InputState::new);
    let clicks = Rc::new(Cell::new(0));
    let cx = addon_window(cx, &state, true, &clicks);
    click(cx, "addon");
    assert!(!is_focused(cx, &state));
}

#[gpui::test]
fn input_group_button_click_calls_handler(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let count = clicks.clone();
    let cx = group_window(cx, move || {
        let count = count.clone();
        selected(
            "button",
            InputGroupButton::new()
                .on_click(move |_, _, _| count.set(count.get() + 1))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn disabled_input_group_button_ignores_clicks(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let count = clicks.clone();
    let cx = group_window(cx, move || {
        let count = count.clone();
        selected(
            "button",
            InputGroupButton::new()
                .disabled(true)
                .on_click(move |_, _, _| count.set(count.get() + 1))
                .child("Go"),
        )
        .into_any_element()
    });
    click(cx, "button");
    assert_eq!(clicks.get(), 0);
}

#[gpui::test]
fn input_group_joins_a_button_group(cx: &mut TestAppContext) {
    let cx = group_window(cx, || {
        ButtonGroup::new()
            .child(selected(
                "button",
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .child(Icon::new(IconName::Plus)),
            ))
            .child(
                InputGroup::new()
                    .w(px(200.))
                    .child(InputGroupInput::new())
                    .child(
                        InputGroupAddon::new().child(selected("icon", Icon::new(IconName::Search))),
                    ),
            )
            .into_any_element()
    });
    let (button, icon) = (bounds(cx, "button"), bounds(cx, "icon"));
    assert_eq!(icon.left() - button.right(), px(8.));
}
