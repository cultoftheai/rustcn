//! Window tests of `Calendar`.

use chrono::NaiveDate;
use gpui::{
    Bounds, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, div, point, prelude::*, px,
};
use rustcn::{Calendar, CalendarCaptionLayout, CalendarMode, DateRange};

use crate::support::{Log, measure, open_window};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

/// A calendar of January 2026 with today on January 15th.
fn january() -> Calendar {
    Calendar::new()
        .today(date(2026, 1, 15))
        .default_month(date(2026, 1, 1))
}

/// A window with `build()` at its top left, and the bounds of the calendar.
fn calendar_window(
    cx: &mut TestAppContext,
    build: impl Fn() -> Calendar + 'static,
) -> (&mut VisualTestContext, Bounds<Pixels>) {
    let cx = open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(div().debug_selector(|| "calendar".into()).child(build()))
            .into_any_element()
    });
    let bounds = cx
        .debug_bounds("calendar")
        .expect("calendar was not rendered");
    (cx, bounds)
}

/// The center of the day in row `row` and column `column` of a 28px grid.
fn day_center(bounds: Bounds<Pixels>, row: usize, column: usize) -> Point<Pixels> {
    bounds.origin
        + point(
            px(8. + 28. * column as f32 + 14.),
            px(8. + 28. + 16. + 19.2 + 8. + 36. * row as f32 + 14.),
        )
}

fn previous(bounds: Bounds<Pixels>) -> Point<Pixels> {
    bounds.origin + point(px(22.), px(22.))
}

fn next(bounds: Bounds<Pixels>) -> Point<Pixels> {
    point(bounds.right() - px(22.), bounds.top() + px(22.))
}

fn click_at(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::none());
    cx.run_until_parked();
}

fn logged<T: Clone>(log: &Log<T>) -> Vec<T> {
    log.borrow().clone()
}

#[gpui::test]
fn calendar_is_seven_cells_and_padding_wide(cx: &mut TestAppContext) {
    let size = measure(cx, || january().into_any_element());
    assert_eq!(size.width, px(212.));
}

#[gpui::test]
fn two_months_are_side_by_side(cx: &mut TestAppContext) {
    let size = measure(cx, || january().number_of_months(2).into_any_element());
    assert_eq!(size.width, px(424.));
}

#[gpui::test]
fn week_numbers_add_a_column(cx: &mut TestAppContext) {
    let size = measure(cx, || january().show_week_number(true).into_any_element());
    assert_eq!(size.width, px(240.));
}

#[gpui::test]
fn cell_size_sets_the_width(cx: &mut TestAppContext) {
    let size = measure(cx, || january().cell_size(px(40.)).into_any_element());
    assert_eq!(size.width, px(296.));
}

#[gpui::test]
fn next_and_previous_move_the_month(cx: &mut TestAppContext) {
    let months: Log<NaiveDate> = Log::default();
    let log = months.clone();
    let (cx, bounds) = calendar_window(cx, move || {
        let log = log.clone();
        january().on_month_change(move |month, _, _| log.borrow_mut().push(month))
    });
    click_at(cx, next(bounds));
    click_at(cx, previous(bounds));
    assert_eq!(logged(&months), vec![date(2026, 2, 1), date(2026, 1, 1)]);
}

#[gpui::test]
fn controlled_month_reports_without_moving(cx: &mut TestAppContext) {
    let months: Log<NaiveDate> = Log::default();
    let log = months.clone();
    let (cx, bounds) = calendar_window(cx, move || {
        let log = log.clone();
        january()
            .month(date(2026, 3, 10))
            .on_month_change(move |month, _, _| log.borrow_mut().push(month))
    });
    click_at(cx, next(bounds));
    click_at(cx, next(bounds));
    assert_eq!(logged(&months), vec![date(2026, 4, 1), date(2026, 4, 1)]);
}

#[gpui::test]
fn clicking_a_day_reports_it(cx: &mut TestAppContext) {
    for (selected, expected) in [
        (None, Some(date(2026, 1, 21))),
        (Some(date(2026, 1, 21)), None),
    ] {
        let days: Log<Option<NaiveDate>> = Log::default();
        let log = days.clone();
        let (cx, bounds) = calendar_window(cx, move || {
            let log = log.clone();
            january()
                .selected(selected)
                .on_select(move |day, _, _| log.borrow_mut().push(day))
        });
        click_at(cx, day_center(bounds, 3, 3));
        assert_eq!(logged(&days), vec![expected]);
    }
}

#[gpui::test]
fn clicking_days_in_range_mode_reports_ranges(cx: &mut TestAppContext) {
    let range = |from, to| {
        Some(DateRange {
            from: date(2026, 1, from),
            to: date(2026, 1, to),
        })
    };
    for (current, row, expected) in [(None, 3, range(21, 21)), (range(21, 21), 2, range(14, 21))] {
        let ranges: Log<Option<DateRange>> = Log::default();
        let log = ranges.clone();
        let (cx, bounds) = calendar_window(cx, move || {
            let log = log.clone();
            january()
                .mode(CalendarMode::Range)
                .selected_range(current)
                .on_select_range(move |range, _, _| log.borrow_mut().push(range))
        });
        click_at(cx, day_center(bounds, row, 3));
        assert_eq!(logged(&ranges), vec![expected]);
    }
}

#[gpui::test]
fn disabled_day_ignores_clicks(cx: &mut TestAppContext) {
    let days: Log<Option<NaiveDate>> = Log::default();
    let log = days.clone();
    let (cx, bounds) = calendar_window(cx, move || {
        let log = log.clone();
        january()
            .disabled_dates([date(2026, 1, 21)])
            .on_select(move |day, _, _| log.borrow_mut().push(day))
    });
    click_at(cx, day_center(bounds, 3, 3));
    assert!(logged(&days).is_empty());
}

#[gpui::test]
fn next_is_disabled_in_the_last_dropdown_month(cx: &mut TestAppContext) {
    let months: Log<NaiveDate> = Log::default();
    let log = months.clone();
    let (cx, bounds) = calendar_window(cx, move || {
        let log = log.clone();
        Calendar::new()
            .today(date(2026, 12, 2))
            .caption_layout(CalendarCaptionLayout::Dropdown)
            .on_month_change(move |month, _, _| log.borrow_mut().push(month))
    });
    click_at(cx, next(bounds));
    assert!(logged(&months).is_empty());
    click_at(cx, previous(bounds));
    assert_eq!(logged(&months), vec![date(2026, 11, 1)]);
}

#[gpui::test]
fn clicking_the_month_dropdown_opens_its_list(cx: &mut TestAppContext) {
    let months: Log<NaiveDate> = Log::default();
    let log = months.clone();
    let (cx, bounds) = calendar_window(cx, move || {
        let log = log.clone();
        january()
            .caption_layout(CalendarCaptionLayout::Dropdown)
            .on_month_change(move |month, _, _| log.borrow_mut().push(month))
    });
    let caption = point(bounds.center().x - px(12.), bounds.top() + px(22.));
    let trigger_bottom = bounds.top() + px(22. + 12.);
    let march = point(caption.x, trigger_bottom + px(4. + 4. + 28. * 2. + 14.));
    click_at(cx, march);
    assert!(logged(&months).is_empty());
    click_at(cx, caption);
    click_at(cx, march);
    assert_eq!(logged(&months), vec![date(2026, 3, 1)]);
}
