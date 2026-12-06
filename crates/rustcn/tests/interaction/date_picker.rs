//! Window tests of the date picker: a `Popover` whose `PopoverContent` holds a `Calendar`.

use std::{cell::Cell, rc::Rc};

use chrono::NaiveDate;
use gpui::{
    AnyElement, Bounds, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, div, point,
    prelude::*, px,
};
use rustcn::{Calendar, CalendarCaptionLayout, Popover, PopoverAlign, PopoverContent};

use crate::support::{Log, open_window, rerender, target};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

/// A calendar of January 2026 with today on January 15th.
fn january() -> Calendar {
    Calendar::new()
        .today(date(2026, 1, 15))
        .default_month(date(2026, 1, 1))
}

/// A popover with the 100x40 target `trigger` and `calendar` in a start-aligned panel
/// without padding, placed 200px from the top and 300px from the left of the window.
fn date_picker(open: bool, changes: &Log<bool>, calendar: Calendar) -> AnyElement {
    let changes = changes.clone();
    let popover = Popover::new()
        .open(open)
        .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
        .trigger(target("trigger", "Pick a date"))
        .child(
            PopoverContent::new()
                .w_auto()
                .p_0()
                .align(PopoverAlign::Start)
                .child(div().debug_selector(|| "calendar".into()).child(calendar)),
        );
    div()
        .flex()
        .items_start()
        .pt(px(200.))
        .pl(px(300.))
        .child(popover)
        .into_any_element()
}

/// A window with an open date picker whose calendar `build` makes, and the log of what the
/// popover reports to `on_open_change`.
fn date_picker_window(
    cx: &mut TestAppContext,
    build: impl Fn() -> Calendar + 'static,
) -> (&mut VisualTestContext, Log<bool>) {
    let changes: Log<bool> = Log::default();
    let log = changes.clone();
    let cx = open_window(cx, move |_, _| date_picker(true, &log, build()));
    rerender(cx);
    (cx, changes)
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect("element was not rendered")
}

/// The center of the day in row `row` and column `column` of a 28px grid.
fn day_center(bounds: Bounds<Pixels>, row: usize, column: usize) -> Point<Pixels> {
    bounds.origin
        + point(
            px(8. + 28. * column as f32 + 14.),
            px(8. + 28. + 16. + 19.2 + 8. + 36. * row as f32 + 14.),
        )
}

fn next(bounds: Bounds<Pixels>) -> Point<Pixels> {
    point(bounds.right() - px(22.), bounds.top() + px(22.))
}

/// Renders the two frames an opening panel needs: one to measure it, one to place it.
fn render_placed_panel(cx: &mut VisualTestContext) {
    rerender(cx);
    rerender(cx);
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn picking_a_day_reports_it_and_keeps_the_popover_open(cx: &mut TestAppContext) {
    let days: Log<Option<NaiveDate>> = Log::default();
    let log = days.clone();
    let (cx, changes) = date_picker_window(cx, move || {
        let log = log.clone();
        january().on_select(move |day, _, _| log.borrow_mut().push(day))
    });
    let calendar = bounds(cx, "calendar");
    click_at(cx, day_center(calendar, 3, 3));
    assert_eq!(*days.borrow(), vec![Some(date(2026, 1, 21))]);
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn picking_a_month_from_the_dropdown_keeps_the_popover_open(cx: &mut TestAppContext) {
    let months: Log<NaiveDate> = Log::default();
    let log = months.clone();
    let (cx, changes) = date_picker_window(cx, move || {
        let log = log.clone();
        january()
            .caption_layout(CalendarCaptionLayout::Dropdown)
            .on_month_change(move |month, _, _| log.borrow_mut().push(month))
    });
    let calendar = bounds(cx, "calendar");
    let caption = point(calendar.center().x - px(12.), calendar.top() + px(22.));
    let march = point(
        caption.x,
        calendar.top() + px(22. + 12. + 4. + 4. + 28. * 2. + 14.),
    );
    click_at(cx, caption);
    render_placed_panel(cx);
    click_at(cx, march);
    assert_eq!(*months.borrow(), vec![date(2026, 3, 1)]);
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn calendar_opens_4px_below_the_trigger_at_its_left_edge(cx: &mut TestAppContext) {
    for (months, width) in [(1, 212.), (2, 424.)] {
        let (cx, _) = date_picker_window(cx, move || january().number_of_months(months));
        let (trigger, calendar) = (bounds(cx, "trigger"), bounds(cx, "calendar"));
        assert_eq!(calendar.left(), trigger.left(), "{months} months");
        assert_eq!(calendar.top(), trigger.bottom() + px(4.), "{months} months");
        assert_eq!(calendar.size.width, px(width), "{months} months");
    }
}

#[gpui::test]
fn reopening_shows_the_month_of_the_selected_date(cx: &mut TestAppContext) {
    let open = Rc::new(Cell::new(true));
    let days: Log<Option<NaiveDate>> = Log::default();
    let changes: Log<bool> = Log::default();
    let (open_flag, log) = (open.clone(), days.clone());
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        let calendar = Calendar::new()
            .today(date(2026, 1, 15))
            .selected(Some(date(2026, 1, 21)))
            .default_month(date(2026, 1, 21))
            .on_select(move |day, _, _| log.borrow_mut().push(day));
        date_picker(open_flag.get(), &changes, calendar)
    });
    rerender(cx);
    let calendar = bounds(cx, "calendar");
    click_at(cx, next(calendar));
    open.set(false);
    rerender(cx);
    open.set(true);
    render_placed_panel(cx);
    let calendar = bounds(cx, "calendar");
    click_at(cx, day_center(calendar, 3, 3));
    assert_eq!(*days.borrow(), vec![None]);
}
