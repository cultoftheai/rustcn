//! Window tests of `Sidebar`.

use gpui::{
    AnyElement, Bounds, Div, IntoElement, Modifiers, Pixels, TestAppContext, VisualTestContext,
    div, point, prelude::*, px,
};
use rustcn::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu, SidebarMenuAction,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
    SidebarMenuSkeleton, SidebarMenuSubButton, SidebarProvider, SidebarRail, SidebarSeparator,
    SidebarSide, SidebarTrigger, SidebarVariant,
};

use crate::support::{Log, click, measure, open_window, target};

/// Opens an 800 x 600 window with the element built by `build`.
fn open_800(
    cx: &mut TestAppContext,
    build: impl Fn() -> AnyElement + 'static,
) -> &mut VisualTestContext {
    open_window(cx, move |_, _| {
        div()
            .w(px(800.))
            .h(px(600.))
            .child(build())
            .into_any_element()
    })
}

/// A box that fills its parent, found by `name`.
fn probe(name: &'static str) -> Div {
    div().debug_selector(move || name.into()).size_full()
}

/// A box as large as `element`, found by `name`.
fn tight(name: &'static str, element: impl IntoElement) -> Div {
    div()
        .flex()
        .items_start()
        .child(div().debug_selector(move || name.into()).child(element))
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect("element was not rendered")
}

/// A provider with `sidebar` and an inset that holds the probe "inset".
fn layout(open: bool, sidebar: Sidebar) -> AnyElement {
    SidebarProvider::new()
        .open(open)
        .sidebar(sidebar)
        .child(SidebarInset::new().child(probe("inset")))
        .into_any_element()
}

fn inset_bounds(cx: &mut TestAppContext, open: bool, build: fn() -> Sidebar) -> Bounds<Pixels> {
    let cx = open_800(cx, move || layout(open, build()));
    bounds(cx, "inset")
}

#[gpui::test]
fn left_sidebar_is_256px_wide_and_the_inset_fills_the_rest(cx: &mut TestAppContext) {
    let cx = open_800(cx, || layout(true, Sidebar::new().child(probe("sidebar"))));
    let (sidebar, inset) = (bounds(cx, "sidebar"), bounds(cx, "inset"));
    assert_eq!((sidebar.left(), sidebar.size.height), (px(0.), px(600.)));
    assert_eq!((inset.left(), inset.right()), (px(256.), px(800.)));
    assert_eq!(inset.size.height, px(600.));
}

#[gpui::test]
fn custom_width_sets_the_expanded_width(cx: &mut TestAppContext) {
    let inset = inset_bounds(cx, true, || Sidebar::new().width(px(320.)));
    assert_eq!(inset.left(), px(320.));
}

#[gpui::test]
fn collapsed_offcanvas_sidebar_gives_the_inset_the_whole_row(cx: &mut TestAppContext) {
    let inset = inset_bounds(cx, false, Sidebar::new);
    assert_eq!((inset.left(), inset.right()), (px(0.), px(800.)));
}

#[gpui::test]
fn collapsed_icon_sidebar_is_48px_wide(cx: &mut TestAppContext) {
    let inset = inset_bounds(cx, false, || {
        Sidebar::new().collapsible(SidebarCollapsible::Icon)
    });
    assert_eq!(inset.left(), px(48.));
}

#[gpui::test]
fn non_collapsible_sidebar_stays_256px_wide_when_closed(cx: &mut TestAppContext) {
    let inset = inset_bounds(cx, false, || {
        Sidebar::new().collapsible(SidebarCollapsible::None)
    });
    assert_eq!(inset.left(), px(256.));
}

#[gpui::test]
fn floating_sidebar_pads_its_box_8px(cx: &mut TestAppContext) {
    let cx = open_800(cx, || {
        layout(
            true,
            Sidebar::new()
                .variant(SidebarVariant::Floating)
                .child(probe("sidebar")),
        )
    });
    let sidebar = bounds(cx, "sidebar");
    assert_eq!(sidebar.origin, point(px(8.), px(8.)));
    assert_eq!(sidebar.right(), px(248.));
}

#[gpui::test]
fn inset_variant_gives_the_inset_an_8px_margin(cx: &mut TestAppContext) {
    let open = inset_bounds(cx, true, || Sidebar::new().variant(SidebarVariant::Inset));
    assert_eq!(open.origin, point(px(256.), px(8.)));
    assert_eq!((open.right(), open.bottom()), (px(792.), px(592.)));
    let collapsed = inset_bounds(cx, false, || {
        Sidebar::new()
            .variant(SidebarVariant::Inset)
            .collapsible(SidebarCollapsible::Icon)
    });
    assert_eq!(collapsed.origin, point(px(66. + 8.), px(8.)));
}

#[gpui::test]
fn right_sidebar_is_at_the_end_of_the_row(cx: &mut TestAppContext) {
    let cx = open_800(cx, || {
        layout(
            true,
            Sidebar::new()
                .side(SidebarSide::Right)
                .child(probe("sidebar")),
        )
    });
    let (sidebar, inset) = (bounds(cx, "sidebar"), bounds(cx, "inset"));
    assert_eq!((inset.left(), inset.right()), (px(0.), px(544.)));
    assert_eq!(sidebar.right(), px(800.));
}

/// A sidebar with a header, content and a footer, each holding a probe.
fn sections() -> AnyElement {
    layout(
        true,
        Sidebar::new()
            .child(SidebarHeader::new().child(probe("header").h(px(10.))))
            .child(SidebarContent::new().child(probe("content").flex_1()))
            .child(SidebarFooter::new().child(probe("footer").h(px(10.)))),
    )
}

#[gpui::test]
fn header_and_footer_pad_their_content_8px(cx: &mut TestAppContext) {
    let cx = open_800(cx, sections);
    let (header, footer) = (bounds(cx, "header"), bounds(cx, "footer"));
    assert_eq!(header.origin, point(px(8.), px(8.)));
    assert_eq!(header.right(), px(255. - 8.));
    assert_eq!(footer.bottom(), px(600. - 8.));
}

#[gpui::test]
fn content_fills_the_space_between_header_and_footer(cx: &mut TestAppContext) {
    let cx = open_800(cx, sections);
    let content = bounds(cx, "content");
    assert_eq!(content.top(), px(26.));
    assert_eq!(content.bottom(), px(600. - 26.));
}

#[gpui::test]
fn group_label_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        SidebarGroupLabel::new()
            .child("Application")
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

fn first_group_child_top(cx: &mut TestAppContext, open: bool) -> Pixels {
    let cx = open_800(cx, move || {
        layout(
            open,
            Sidebar::new().collapsible(SidebarCollapsible::Icon).child(
                SidebarGroup::new()
                    .child(SidebarGroupLabel::new().child("Application"))
                    .child(probe("next").h(px(10.))),
            ),
        )
    });
    bounds(cx, "next").top()
}

#[gpui::test]
fn group_label_takes_no_space_in_icon_mode(cx: &mut TestAppContext) {
    assert_eq!(first_group_child_top(cx, true), px(8. + 32.));
    assert_eq!(first_group_child_top(cx, false), px(8.));
}

#[gpui::test]
fn group_action_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        tight(
            "action",
            SidebarGroupAction::new().on_click(move |_, _, _| log.borrow_mut().push(())),
        )
        .into_any_element()
    });
    click(cx, "action");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn menu_button_sizes_are_32_28_and_48px_high(cx: &mut TestAppContext) {
    let cases = [
        (SidebarMenuButtonSize::Default, 32.),
        (SidebarMenuButtonSize::Small, 28.),
        (SidebarMenuButtonSize::Large, 48.),
    ];
    for (size, height) in cases {
        let measured = measure(cx, move || {
            SidebarMenuButton::new()
                .size(size)
                .child("Home")
                .into_any_element()
        });
        assert_eq!(measured.height, px(height), "{size:?}");
    }
}

fn menu_button_clicks(cx: &mut TestAppContext, disabled: bool) -> usize {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            SidebarMenuButton::new()
                .disabled(disabled)
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Home"),
        )
        .into_any_element()
    });
    click(cx, "button");
    clicks.borrow().len()
}

#[gpui::test]
fn menu_button_click_calls_handler(cx: &mut TestAppContext) {
    assert_eq!(menu_button_clicks(cx, false), 1);
}

#[gpui::test]
fn disabled_menu_button_ignores_clicks(cx: &mut TestAppContext) {
    assert_eq!(menu_button_clicks(cx, true), 0);
}

#[gpui::test]
fn menu_button_is_a_32px_square_in_icon_mode(cx: &mut TestAppContext) {
    for size in [SidebarMenuButtonSize::Default, SidebarMenuButtonSize::Large] {
        let cx = open_800(cx, move || {
            layout(
                false,
                Sidebar::new().collapsible(SidebarCollapsible::Icon).child(
                    SidebarMenu::new().child(SidebarMenuItem::new().child(tight(
                        "button",
                        SidebarMenuButton::new().size(size).child("Home"),
                    ))),
                ),
            )
        });
        let button = bounds(cx, "button");
        assert_eq!(button.size, gpui::size(px(32.), px(32.)), "{size:?}");
    }
}

#[gpui::test]
fn menu_action_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        tight(
            "action",
            SidebarMenuAction::new().on_click(move |_, _, _| log.borrow_mut().push(())),
        )
        .into_any_element()
    });
    click(cx, "action");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn menu_badge_is_20px_high_at_the_top_right(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "item".into())
            .w(px(200.))
            .child(
                SidebarMenuItem::new()
                    .child(SidebarMenuButton::new().child("Inbox"))
                    .child(SidebarMenuBadge::new().child(probe("badge").w(px(16.)))),
            )
            .into_any_element()
    });
    let (item, badge) = (bounds(cx, "item"), bounds(cx, "badge"));
    assert_eq!(badge.size.height, px(20.));
    assert_eq!(badge.top(), item.top() + px(6.));
    assert_eq!(badge.right(), item.right() - px(4. + 4.));
}

#[gpui::test]
fn menu_skeleton_is_32px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        SidebarMenuSkeleton::new()
            .show_icon(true)
            .w(px(200.))
            .into_any_element()
    });
    assert_eq!(size.height, px(32.));
}

#[gpui::test]
fn sub_button_is_28px_high(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        SidebarMenuSubButton::new()
            .child("History")
            .into_any_element()
    });
    assert_eq!(size.height, px(28.));
}

fn sub_button_clicks(cx: &mut TestAppContext, disabled: bool) -> usize {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "button",
            SidebarMenuSubButton::new()
                .disabled(disabled)
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("History"),
        )
        .into_any_element()
    });
    click(cx, "button");
    clicks.borrow().len()
}

#[gpui::test]
fn sub_button_click_calls_handler(cx: &mut TestAppContext) {
    assert_eq!(sub_button_clicks(cx, false), 1);
}

#[gpui::test]
fn disabled_sub_button_ignores_clicks(cx: &mut TestAppContext) {
    assert_eq!(sub_button_clicks(cx, true), 0);
}

/// The values a provider reports when `act` runs in its window.
fn reported(
    cx: &mut TestAppContext,
    open: bool,
    sidebar: fn() -> Sidebar,
    act: impl FnOnce(&mut VisualTestContext),
) -> Vec<bool> {
    let values: Log<bool> = Log::default();
    let log = values.clone();
    let cx = open_800(cx, move || {
        let log = log.clone();
        SidebarProvider::new()
            .open(open)
            .on_open_change(move |open, _, _| log.borrow_mut().push(open))
            .sidebar(sidebar())
            .child(
                SidebarInset::new()
                    .child(tight("trigger", SidebarTrigger::new()))
                    .child(probe("inset")),
            )
            .into_any_element()
    });
    act(cx);
    values.borrow().clone()
}

#[gpui::test]
fn trigger_click_reports_the_opposite_state(cx: &mut TestAppContext) {
    let click_trigger = |cx: &mut VisualTestContext| click(cx, "trigger");
    assert_eq!(reported(cx, true, Sidebar::new, click_trigger), vec![false]);
    assert_eq!(reported(cx, false, Sidebar::new, click_trigger), vec![true]);
}

#[gpui::test]
fn secondary_b_toggles_the_sidebar(cx: &mut TestAppContext) {
    let values = reported(cx, true, Sidebar::new, |cx| {
        click(cx, "inset");
        cx.simulate_keystrokes("secondary-b");
    });
    assert_eq!(values, vec![false]);
}

#[gpui::test]
fn rail_click_reports_the_opposite_state(cx: &mut TestAppContext) {
    let click_at = |x: f32| {
        move |cx: &mut VisualTestContext| {
            cx.simulate_click(point(px(x), px(300.)), Modifiers::none())
        }
    };
    let open = reported(
        cx,
        true,
        || Sidebar::new().child(SidebarRail::new()),
        click_at(258.),
    );
    assert_eq!(open, vec![false]);
    let collapsed = reported(
        cx,
        false,
        || {
            Sidebar::new()
                .collapsible(SidebarCollapsible::Icon)
                .child(SidebarRail::new())
        },
        click_at(50.),
    );
    assert_eq!(collapsed, vec![true]);
}

/// The bounds of `element` in a 200px wide column.
fn bounds_in_column(cx: &mut TestAppContext, build: fn() -> AnyElement) -> Bounds<Pixels> {
    let seen: Log<Bounds<Pixels>> = Log::default();
    let log = seen.clone();
    open_window(cx, move |_, _| {
        let log = log.clone();
        div()
            .flex()
            .flex_col()
            .w(px(200.))
            .on_children_prepainted(move |children, _, _| *log.borrow_mut() = children)
            .child(build())
            .into_any_element()
    });
    seen.borrow()
        .first()
        .copied()
        .expect("element was not rendered")
}

#[gpui::test]
fn separator_is_inset_8px(cx: &mut TestAppContext) {
    let separator = bounds_in_column(cx, || SidebarSeparator::new().into_any_element());
    assert_eq!((separator.left(), separator.right()), (px(8.), px(192.)));
    assert_eq!(separator.size.height, px(1.));
}

#[gpui::test]
fn sidebar_input_is_32px_high_and_full_width(cx: &mut TestAppContext) {
    let input = bounds_in_column(cx, || {
        SidebarInput::new().placeholder("Search").into_any_element()
    });
    assert_eq!(input.size, gpui::size(px(200.), px(32.)));
}

#[gpui::test]
fn trigger_outside_a_provider_does_nothing(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        tight("trigger", SidebarTrigger::new()).into_any_element()
    });
    click(cx, "trigger");
    assert_eq!(bounds(cx, "trigger").size, gpui::size(px(28.), px(28.)));
}
