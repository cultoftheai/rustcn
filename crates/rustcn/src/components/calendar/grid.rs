//! The dates of a [`Calendar`](super::Calendar): the weeks of a month, the week numbers,
//! month arithmetic and the bounds of the dropdown navigation.

use chrono::{Datelike, Days, NaiveDate};

/// The first day of the month of `date`.
pub(super) fn first_of_month(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.day0().into())
}

/// The first day of the month `count` months after the month of `month` (before it when
/// `count` is negative).
pub(super) fn add_months(month: NaiveDate, count: i32) -> NaiveDate {
    let index = month.year() * 12 + month.month0() as i32 + count;
    NaiveDate::from_ymd_opt(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1)
        .unwrap_or_else(|| first_of_month(month))
}

/// The last day of the month of `month`.
pub(super) fn last_of_month(month: NaiveDate) -> NaiveDate {
    add_months(month, 1) - Days::new(1)
}

/// The rows of the month of `month`, from the Sunday on or before its first day to the
/// Saturday on or after its last day. With `fixed_weeks`, rows are added until there are six.
pub(super) fn month_weeks(month: NaiveDate, fixed_weeks: bool) -> Vec<[NaiveDate; 7]> {
    let first = first_of_month(month);
    let last = last_of_month(month);
    let mut sunday = sunday_on_or_before(first);
    let mut weeks = Vec::new();
    while sunday <= last || (fixed_weeks && weeks.len() < 6) {
        weeks.push(week_from(sunday));
        sunday = sunday + Days::new(7);
    }
    weeks
}

/// The week number of the row that starts on `sunday`: the row of January 1st is week 1.
pub(super) fn week_number(sunday: NaiveDate) -> u32 {
    let year = (sunday + Days::new(6)).year();
    let january_first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(sunday);
    let first = sunday_on_or_before(january_first);
    ((sunday - first).num_days() / 7 + 1) as u32
}

/// The week number of the week that starts on `sunday`, with two digits: react-day-picker
/// `formatWeekNumber`.
pub(super) fn week_label(sunday: NaiveDate) -> String {
    format!("{:02}", week_number(sunday))
}

/// The first days of the first and the last month the dropdowns reach: January a hundred
/// years ago and December of this year.
pub(super) fn dropdown_bounds(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let first = |year: i32, month: u32| NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(today);
    (first(today.year() - 100, 1), first(today.year(), 12))
}

fn sunday_on_or_before(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.weekday().num_days_from_sunday().into())
}

fn week_from(sunday: NaiveDate) -> [NaiveDate; 7] {
    std::array::from_fn(|ix| sunday + Days::new(ix as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn january_2026_has_five_weeks_from_sunday() {
        let weeks = month_weeks(date(2026, 1, 15), false);
        assert_eq!(weeks.len(), 5);
        assert_eq!(weeks[0][0], date(2025, 12, 28));
        assert_eq!(weeks[4][6], date(2026, 1, 31));
    }

    #[test]
    fn fixed_weeks_pad_to_six_rows() {
        let january = month_weeks(date(2026, 1, 1), true);
        assert_eq!(january.len(), 6);
        assert_eq!(january[5][0], date(2026, 2, 1));
        assert_eq!(january[5][6], date(2026, 2, 7));

        assert_eq!(month_weeks(date(2015, 2, 1), false).len(), 4);
        let february = month_weeks(date(2015, 2, 1), true);
        assert_eq!(february.len(), 6);
        assert_eq!(february[5][6], date(2015, 3, 14));
    }

    #[test]
    fn week_numbers_count_from_the_week_of_january_first() {
        assert_eq!(week_number(date(2025, 12, 28)), 1);
        assert_eq!(week_number(date(2026, 1, 4)), 2);
        assert_eq!(week_number(date(2026, 12, 27)), 1);
        assert_eq!(week_number(date(2026, 12, 20)), 52);
    }

    #[test]
    fn week_labels_have_two_digits() {
        assert_eq!(week_label(date(2025, 12, 28)), "01");
        assert_eq!(week_label(date(2026, 12, 20)), "52");
    }

    #[test]
    fn dropdown_bounds_span_a_hundred_years_up_to_this_year() {
        assert_eq!(
            dropdown_bounds(date(2026, 12, 2)),
            (date(1926, 1, 1), date(2026, 12, 1))
        );
    }

    #[test]
    fn months_add_across_years() {
        assert_eq!(add_months(date(2026, 1, 20), -1), date(2025, 12, 1));
        assert_eq!(add_months(date(2026, 12, 5), 1), date(2027, 1, 1));
        assert_eq!(add_months(date(2026, 5, 5), 0), date(2026, 5, 1));
        assert_eq!(first_of_month(date(2026, 5, 31)), date(2026, 5, 1));
        assert_eq!(last_of_month(date(2024, 2, 3)), date(2024, 2, 29));
    }
}
