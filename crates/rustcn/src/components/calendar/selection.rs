//! The click rules of a [`Calendar`](super::Calendar): which day or range a click reports,
//! and how a day is selected.

use chrono::NaiveDate;

use super::{CalendarMode, DateRange};

/// How a day is selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DaySelection {
    None,
    Single,
    RangeStart,
    RangeMiddle,
    RangeEnd,
    RangeStartEnd,
}

/// The selection after a click on `day` in single mode: the day, or nothing when it was
/// already selected.
pub(super) fn toggle_single(selected: Option<NaiveDate>, day: NaiveDate) -> Option<NaiveDate> {
    (selected != Some(day)).then_some(day)
}

/// The range after a click on `day`, like `addToRange` of react-day-picker.
pub(super) fn add_to_range(range: Option<DateRange>, day: NaiveDate) -> Option<DateRange> {
    let Some(DateRange { from, to }) = range else {
        return Some(DateRange { from: day, to: day });
    };
    let range = |from, to| Some(DateRange { from, to });
    if from == to && day == from {
        None
    } else if day == from {
        range(from, from)
    } else if day == to {
        range(day, day)
    } else if day < from {
        range(day, to)
    } else {
        range(from, day)
    }
}

/// How `day` is selected in `mode`.
pub(super) fn day_selection(
    mode: CalendarMode,
    selected: Option<NaiveDate>,
    range: Option<DateRange>,
    day: NaiveDate,
) -> DaySelection {
    match mode {
        CalendarMode::Single if selected == Some(day) => DaySelection::Single,
        CalendarMode::Single => DaySelection::None,
        CalendarMode::Range => range.map_or(DaySelection::None, |range| range_part(range, day)),
    }
}

fn range_part(DateRange { from, to }: DateRange, day: NaiveDate) -> DaySelection {
    match (day == from, day == to) {
        (true, true) => DaySelection::RangeStartEnd,
        (true, false) => DaySelection::RangeStart,
        (false, true) => DaySelection::RangeEnd,
        _ if from < day && day < to => DaySelection::RangeMiddle,
        _ => DaySelection::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, day).unwrap()
    }

    fn range(from: u32, to: u32) -> Option<DateRange> {
        Some(DateRange {
            from: date(from),
            to: date(to),
        })
    }

    #[test]
    fn toggle_single_selects_and_clears() {
        assert_eq!(toggle_single(None, date(5)), Some(date(5)));
        assert_eq!(toggle_single(Some(date(4)), date(5)), Some(date(5)));
        assert_eq!(toggle_single(Some(date(5)), date(5)), None);
    }

    #[test]
    fn add_to_range_follows_day_picker() {
        assert_eq!(add_to_range(None, date(10)), range(10, 10));
        assert_eq!(add_to_range(range(10, 10), date(10)), None);
        assert_eq!(add_to_range(range(10, 20), date(10)), range(10, 10));
        assert_eq!(add_to_range(range(10, 20), date(20)), range(20, 20));
        assert_eq!(add_to_range(range(10, 20), date(5)), range(5, 20));
        assert_eq!(add_to_range(range(10, 20), date(15)), range(10, 15));
        assert_eq!(add_to_range(range(10, 20), date(25)), range(10, 25));
    }

    #[test]
    fn day_selection_marks_the_parts_of_a_range() {
        let single = |day| day_selection(CalendarMode::Single, Some(date(5)), None, date(day));
        assert_eq!(single(5), DaySelection::Single);
        assert_eq!(single(6), DaySelection::None);
        let ranged = |day| day_selection(CalendarMode::Range, None, range(10, 12), date(day));
        assert_eq!(ranged(9), DaySelection::None);
        assert_eq!(ranged(10), DaySelection::RangeStart);
        assert_eq!(ranged(11), DaySelection::RangeMiddle);
        assert_eq!(ranged(12), DaySelection::RangeEnd);
        assert_eq!(
            day_selection(CalendarMode::Range, None, range(3, 3), date(3)),
            DaySelection::RangeStartEnd
        );
    }
}
