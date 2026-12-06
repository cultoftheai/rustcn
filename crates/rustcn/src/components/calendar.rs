//! shadcn `<Calendar>`.

use std::{collections::HashSet, panic::Location, rc::Rc};

use chrono::{Datelike, Local, NaiveDate};
use gpui::{
    AnyElement, App, Corners, Div, ElementId, Entity, FontWeight, Hsla, Pixels, SharedString,
    Stateful, StyleRefinement, Window, div, prelude::*, px, relative,
};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        native_select::{NativeSelect, NativeSelectOption},
    },
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

mod grid;
mod selection;

use grid::{add_months, dropdown_bounds, first_of_month, last_of_month, month_weeks, week_label};
use selection::{DaySelection, add_to_range, day_selection, toggle_single};

/// What a click on a day selects: one day or a range. shadcn `mode`.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarMode {
    #[default]
    Single,
    Range,
}

/// What the caption of a month shows. shadcn `captionLayout`.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarCaptionLayout {
    /// The month and the year as a label.
    #[default]
    Label,
    /// A month and a year dropdown.
    Dropdown,
}

/// A selected range. `from <= to`; a one-day range has `from == to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

/// A day of the grid, as given to [`Calendar::day_text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    pub date: NaiveDate,
    /// The day belongs to the month before or after the displayed month.
    pub outside: bool,
}

type SelectHandler = dyn Fn(Option<NaiveDate>, &mut Window, &mut App);
type RangeHandler = dyn Fn(Option<DateRange>, &mut Window, &mut App);
type MonthHandler = dyn Fn(NaiveDate, &mut Window, &mut App);
type MonthFormat = dyn Fn(NaiveDate) -> SharedString;
type DayText = dyn Fn(CalendarDay) -> Option<SharedString>;

/// The weekday headers, Sunday first.
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// A month grid to pick a date or a range. The selection is controlled: keep it in your view
/// and update it in [`Calendar::on_select`] or [`Calendar::on_select_range`]. Its id defaults
/// to the call site of [`Calendar::new`] and keys the displayed month.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    mode: CalendarMode,
    selected: Option<NaiveDate>,
    on_select: Option<Rc<SelectHandler>>,
    selected_range: Option<DateRange>,
    on_select_range: Option<Rc<RangeHandler>>,
    month: Option<NaiveDate>,
    default_month: Option<NaiveDate>,
    on_month_change: Option<Rc<MonthHandler>>,
    number_of_months: usize,
    caption_layout: CalendarCaptionLayout,
    format_month_dropdown: Option<Rc<MonthFormat>>,
    fixed_weeks: bool,
    show_week_number: bool,
    disabled_dates: HashSet<NaiveDate>,
    line_through_dates: HashSet<NaiveDate>,
    day_text: Option<Rc<DayText>>,
    cell_size: Pixels,
    today: Option<NaiveDate>,
    style: StyleRefinement,
}

impl_styled!(Calendar);

impl Default for Calendar {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Calendar {
    /// A single-date calendar of the current month, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            mode: CalendarMode::default(),
            selected: None,
            on_select: None,
            selected_range: None,
            on_select_range: None,
            month: None,
            default_month: None,
            on_month_change: None,
            number_of_months: 1,
            caption_layout: CalendarCaptionLayout::default(),
            format_month_dropdown: None,
            fixed_weeks: false,
            show_week_number: false,
            disabled_dates: HashSet::new(),
            line_through_dates: HashSet::new(),
            day_text: None,
            cell_size: px(28.),
            today: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which also keys the displayed month.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Whether a click selects one day or a range.
    pub fn mode(mut self, mode: CalendarMode) -> Self {
        self.mode = mode;
        self
    }

    /// The selected day, in single mode.
    pub fn selected(mut self, date: Option<NaiveDate>) -> Self {
        self.selected = date;
        self
    }

    /// Called in single mode with the clicked day, or `None` when the selected day is clicked.
    pub fn on_select(
        mut self,
        handler: impl Fn(Option<NaiveDate>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// The selected range, in range mode.
    pub fn selected_range(mut self, range: Option<DateRange>) -> Self {
        self.selected_range = range;
        self
    }

    /// Called in range mode with the range after a click.
    pub fn on_select_range(
        mut self,
        handler: impl Fn(Option<DateRange>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_range = Some(Rc::new(handler));
        self
    }

    /// Shows the month of `month` first, whatever the navigation does: the month is controlled.
    pub fn month(mut self, month: NaiveDate) -> Self {
        self.month = Some(month);
        self
    }

    /// The month shown first until the user navigates. Defaults to the month of today.
    pub fn default_month(mut self, month: NaiveDate) -> Self {
        self.default_month = Some(month);
        self
    }

    /// Called with the first day of the new first month after every navigation.
    pub fn on_month_change(
        mut self,
        handler: impl Fn(NaiveDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    /// How many months are shown side by side. Values below 1 count as 1.
    pub fn number_of_months(mut self, count: usize) -> Self {
        self.number_of_months = count.max(1);
        self
    }

    /// What the caption of a month shows.
    pub fn caption_layout(mut self, layout: CalendarCaptionLayout) -> Self {
        self.caption_layout = layout;
        self
    }

    /// Formats the options of the month dropdown. Defaults to the short month name ("Jan").
    pub fn format_month_dropdown(
        mut self,
        format: impl Fn(NaiveDate) -> SharedString + 'static,
    ) -> Self {
        self.format_month_dropdown = Some(Rc::new(format));
        self
    }

    /// Always shows six rows.
    pub fn fixed_weeks(mut self, fixed: bool) -> Self {
        self.fixed_weeks = fixed;
        self
    }

    /// Shows the week number of every row in a first column.
    pub fn show_week_number(mut self, show: bool) -> Self {
        self.show_week_number = show;
        self
    }

    /// Days that cannot be clicked: muted, the cell and its button each at half opacity.
    pub fn disabled_dates(mut self, dates: impl IntoIterator<Item = NaiveDate>) -> Self {
        self.disabled_dates.extend(dates);
        self
    }

    /// Days whose number has a line through it. Their cell stays opaque even when disabled; a
    /// disabled button is still half transparent.
    pub fn line_through_dates(mut self, dates: impl IntoIterator<Item = NaiveDate>) -> Self {
        self.line_through_dates.extend(dates);
        self
    }

    /// A small text under the number of a day, or nothing for `None`.
    pub fn day_text(
        mut self,
        text: impl Fn(CalendarDay) -> Option<SharedString> + 'static,
    ) -> Self {
        self.day_text = Some(Rc::new(text));
        self
    }

    /// The side of a day cell, the caption height and the navigation button size.
    pub fn cell_size(mut self, size: Pixels) -> Self {
        self.cell_size = size;
        self
    }

    /// The day marked as today. Defaults to the local date.
    pub fn today(mut self, today: NaiveDate) -> Self {
        self.today = Some(today);
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let today = self.today.unwrap_or_else(|| Local::now().date_naive());
        let start = first_of_month(self.default_month.unwrap_or(today));
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| start);
        let first = self.month.map_or(*state.read(cx), first_of_month);
        let bounds = (self.caption_layout == CalendarCaptionLayout::Dropdown)
            .then(|| dropdown_bounds(today));
        let navigator = Navigator {
            state,
            controlled: self.month.is_some(),
            on_month_change: self.on_month_change.clone(),
        };
        let view = View {
            today,
            bounds,
            navigator,
            theme,
        };
        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .p_2()
            .bg(view.theme.background)
            .text_color(view.theme.foreground);
        root.style().refine(&self.style);
        root.child(self.months(first, &view))
    }
}

/// What every part of a render needs.
struct View {
    today: NaiveDate,
    bounds: Option<(NaiveDate, NaiveDate)>,
    navigator: Navigator,
    theme: Theme,
}

/// Moves the displayed month and reports it.
#[derive(Clone)]
struct Navigator {
    state: Entity<NaiveDate>,
    controlled: bool,
    on_month_change: Option<Rc<MonthHandler>>,
}

impl Navigator {
    /// Reports `month` as the new first month, and shows it unless the month is controlled.
    fn go(&self, month: NaiveDate, window: &mut Window, cx: &mut App) {
        if let Some(handler) = &self.on_month_change {
            handler(month, window, cx);
        }
        if !self.controlled {
            self.state.update(cx, |state, cx| {
                *state = month;
                cx.notify();
            });
        }
    }
}

impl Calendar {
    /// The months side by side, with the navigation above them.
    fn months(&self, first: NaiveDate, view: &View) -> Div {
        let months = (0..self.number_of_months)
            .map(|ix| self.month_view(add_months(first, ix as i32), ix, view));
        div()
            .relative()
            .flex()
            .flex_row()
            .gap_4()
            .children(months)
            .child(self.nav(first, view))
    }

    /// The previous button at the left and the next button at the right of the first row.
    fn nav(&self, first: NaiveDate, view: &View) -> Div {
        let last = add_months(first, self.number_of_months as i32 - 1);
        let (at_start, at_end) = view
            .bounds
            .map_or((false, false), |(start, end)| (first <= start, last >= end));
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .flex()
            .items_center()
            .justify_between()
            .gap_1()
            .child(self.nav_button(
                "previous",
                IconName::ChevronLeft,
                add_months(first, -1),
                at_start,
                view,
            ))
            .child(self.nav_button(
                "next",
                IconName::ChevronRight,
                add_months(first, 1),
                at_end,
                view,
            ))
    }

    fn nav_button(
        &self,
        name: &'static str,
        icon: IconName,
        target: NaiveDate,
        disabled: bool,
        view: &View,
    ) -> Button {
        let navigator = view.navigator.clone();
        Button::new()
            .id(self.child_id(name))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .w(self.cell_size)
            .h(self.cell_size)
            .disabled(disabled)
            .on_click(move |_, window, cx| navigator.go(target, window, cx))
            .child(Icon::new(icon))
    }

    /// The caption, the weekday headers and the weeks of the month of `month`.
    fn month_view(&self, month: NaiveDate, ix: usize, view: &View) -> Div {
        let weeks = month_weeks(month, self.fixed_weeks)
            .into_iter()
            .map(|week| self.week(week, month, view));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.caption(month, ix, view))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(self.weekdays(&view.theme))
                    .children(weeks),
            )
    }

    /// The month and year label, or their dropdowns.
    fn caption(&self, month: NaiveDate, ix: usize, view: &View) -> Div {
        let caption = div()
            .flex()
            .w_full()
            .h(self.cell_size)
            .items_center()
            .justify_center()
            .px(self.cell_size);
        match (self.caption_layout, view.bounds) {
            (CalendarCaptionLayout::Dropdown, Some(bounds)) => {
                caption.child(self.dropdowns(month, ix, bounds, view))
            }
            _ => caption.child(
                div()
                    .text_size(view.theme.text_sm)
                    .line_height(px(20.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(caption_label(month)),
            ),
        }
    }

    /// The month and the year dropdown of the displayed month `ix`.
    fn dropdowns(
        &self,
        month: NaiveDate,
        ix: usize,
        (start, end): (NaiveDate, NaiveDate),
        view: &View,
    ) -> Div {
        let pick = |navigator: Navigator, chosen: fn(NaiveDate, &str) -> Option<NaiveDate>| {
            move |value: SharedString, window: &mut Window, cx: &mut App| {
                if let Some(target) = chosen(month, &value) {
                    navigator.go(add_months(target, -(ix as i32)), window, cx);
                }
            }
        };
        let months = month_options(month.year(), self.format_month_dropdown.as_deref());
        let years = (start.year()..=end.year()).map(|year| (year, year.to_string().into()));
        div()
            .flex()
            .w_full()
            .h(self.cell_size)
            .items_center()
            .justify_center()
            .gap_1p5()
            .child(
                self.dropdown(format!("month-{ix}"), month.month(), months)
                    .on_change(pick(view.navigator.clone(), |month, value| {
                        chosen_month(month, 0, value.parse().ok()?, month.year()).into()
                    })),
            )
            .child(
                self.dropdown(format!("year-{ix}"), month.year(), years)
                    .on_change(pick(view.navigator.clone(), |month, value| {
                        chosen_month(month, 0, month.month(), value.parse().ok()?).into()
                    })),
            )
    }

    fn dropdown<T: ToString>(
        &self,
        name: String,
        value: T,
        options: impl IntoIterator<Item = (T, SharedString)>,
    ) -> NativeSelect {
        NativeSelect::new()
            .id(self.child_id(name))
            .calendar_caption()
            .value(value.to_string())
            .children(options.into_iter().map(|(value, label)| {
                NativeSelectOption::new()
                    .value(value.to_string())
                    .child(label)
            }))
    }

    /// The row of weekday headers, after an empty cell above the week numbers.
    fn weekdays(&self, theme: &Theme) -> Div {
        let header = |name: &'static str| {
            div()
                .w(self.cell_size)
                .flex()
                .justify_center()
                .text_size(px(12.8))
                .line_height(relative(1.5))
                .text_color(theme.muted_foreground)
                .child(name)
        };
        div()
            .flex()
            .when(self.show_week_number, |row| {
                row.child(div().w(self.cell_size))
            })
            .children(WEEKDAYS.map(header))
    }

    /// A row of seven days, after its week number.
    fn week(&self, week: [NaiveDate; 7], month: NaiveDate, view: &View) -> Div {
        let days = week
            .into_iter()
            .enumerate()
            .map(|(column, date)| self.day(date, month, column, view));
        div()
            .flex()
            .mt_2()
            .when(self.show_week_number, |row| {
                row.child(self.week_number(week[0], &view.theme))
            })
            .children(days)
    }

    fn week_number(&self, sunday: NaiveDate, theme: &Theme) -> Div {
        div()
            .size(self.cell_size)
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(12.8))
            .text_color(theme.muted_foreground)
            .child(week_label(sunday))
    }

    /// A day cell: the day button on the cell background, or an empty cell past the bounds.
    fn day(&self, date: NaiveDate, month: NaiveDate, column: usize, view: &View) -> AnyElement {
        if is_hidden(date, view.bounds) {
            return div().size(self.cell_size).into_any_element();
        }
        let outside = first_of_month(date) != month;
        let state = DayState {
            selection: day_selection(self.mode, self.selected, self.selected_range, date),
            today: date == view.today,
            outside,
            disabled: self.disabled_dates.contains(&date),
            line_through: self.line_through_dates.contains(&date),
            column,
        };
        let style = day_style(state, &view.theme);
        let text = self
            .day_text
            .as_ref()
            .and_then(|text| text(CalendarDay { date, outside }));
        let button = self.day_button(date, &style, text, &view.theme);
        let button = if state.disabled {
            button
        } else {
            self.clickable(button, date, &style, &view.theme)
        };
        with_corners(div().relative().size(self.cell_size), style.cell_corners)
            .opacity(style.opacity)
            .when_some(style.cell_background, |cell, background| {
                cell.bg(background)
            })
            .child(button)
            .into_any_element()
    }

    fn day_button(
        &self,
        date: NaiveDate,
        style: &DayStyle,
        text: Option<SharedString>,
        theme: &Theme,
    ) -> Stateful<Div> {
        let number = div()
            .when(style.line_through, |number| number.line_through())
            .child(date.day().to_string());
        let button = div()
            .id(self.child_id(date.to_string()))
            .size(self.cell_size)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .text_size(theme.text_sm)
            .line_height(relative(1.))
            .text_color(style.foreground)
            .opacity(style.button_opacity)
            .when_some(style.background, |button, background| button.bg(background))
            .child(number)
            .when_some(text, |button, text| {
                button.child(div().text_size(theme.text_xs).opacity(0.7).child(text))
            });
        with_corners(button, style.corners)
    }

    /// Adds the hover background and the click that reports the new selection.
    fn clickable(
        &self,
        button: Stateful<Div>,
        date: NaiveDate,
        style: &DayStyle,
        theme: &Theme,
    ) -> Stateful<Div> {
        let foreground = theme.foreground;
        let selector = Selector {
            mode: self.mode,
            selected: self.selected,
            range: self.selected_range,
            on_select: self.on_select.clone(),
            on_select_range: self.on_select_range.clone(),
        };
        button
            .when_some(style.hover_background, |button, hover| {
                button.hover(move |style| style.bg(hover).text_color(foreground))
            })
            .on_click(move |_, window, cx| selector.click(date, window, cx))
    }

    fn child_id(&self, name: impl Into<SharedString>) -> ElementId {
        ElementId::NamedChild(Box::new(self.id.clone()), name.into())
    }
}

/// Reports the selection after a click on a day.
struct Selector {
    mode: CalendarMode,
    selected: Option<NaiveDate>,
    range: Option<DateRange>,
    on_select: Option<Rc<SelectHandler>>,
    on_select_range: Option<Rc<RangeHandler>>,
}

impl Selector {
    fn click(&self, day: NaiveDate, window: &mut Window, cx: &mut App) {
        match (self.mode, &self.on_select, &self.on_select_range) {
            (CalendarMode::Single, Some(handler), _) => {
                handler(toggle_single(self.selected, day), window, cx)
            }
            (CalendarMode::Range, _, Some(handler)) => {
                handler(add_to_range(self.range, day), window, cx)
            }
            _ => {}
        }
    }
}

/// Whether `date` is before the first or after the last month the dropdowns reach.
fn is_hidden(date: NaiveDate, bounds: Option<(NaiveDate, NaiveDate)>) -> bool {
    bounds.is_some_and(|(start, end)| date < start || date > last_of_month(end))
}

fn with_corners<E: Styled>(element: E, corners: Corners<Pixels>) -> E {
    element
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_bl(corners.bottom_left)
        .rounded_br(corners.bottom_right)
}

/// The caption label: "January 2026".
fn caption_label(month: NaiveDate) -> SharedString {
    month.format("%B %Y").to_string().into()
}

/// The options of the month dropdown: the month numbers 1 to 12 and their labels, short month
/// names unless `format` is given.
fn month_options(year: i32, format: Option<&MonthFormat>) -> Vec<(u32, SharedString)> {
    (1..=12)
        .filter_map(|month| NaiveDate::from_ymd_opt(year, month, 1))
        .map(|date| {
            let label = match format {
                Some(format) => format(date),
                None => date.format("%b").to_string().into(),
            };
            (date.month(), label)
        })
        .collect()
}

/// The first displayed month after choosing `month` and `year` in the caption of the
/// displayed month `index`.
fn chosen_month(caption_month: NaiveDate, index: usize, month: u32, year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, 1).map_or(first_of_month(caption_month), |chosen| {
        add_months(chosen, -(index as i32))
    })
}

/// What decides the look of a day.
#[derive(Clone, Copy, Debug)]
struct DayState {
    selection: DaySelection,
    today: bool,
    outside: bool,
    disabled: bool,
    line_through: bool,
    /// 0 is Sunday.
    column: usize,
}

/// The look of a day: its cell and its button.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DayStyle {
    cell_background: Option<Hsla>,
    cell_corners: Corners<Pixels>,
    background: Option<Hsla>,
    foreground: Hsla,
    corners: Corners<Pixels>,
    hover_background: Option<Hsla>,
    opacity: f32,
    button_opacity: f32,
    line_through: bool,
}

/// The nova classes of a day: `range_start`, `range_middle`, `range_end`, `today`,
/// `outside`, `disabled` and the selected states of `CalendarDayButton`.
fn day_style(day: DayState, theme: &Theme) -> DayStyle {
    let (cell_background, cell_corners) = cell_look(day, theme);
    let (background, foreground, corners) = button_look(day, theme);
    let hover = match theme.mode() {
        ThemeMode::Dark => theme.muted.opacity(0.5),
        ThemeMode::Light => theme.muted,
    };
    let idle = day.selection == DaySelection::None && !day.disabled;
    DayStyle {
        cell_background,
        cell_corners,
        background,
        foreground,
        corners: row_edge_corners(corners, day, theme.radius_md),
        hover_background: idle.then_some(hover),
        opacity: if day.disabled && !day.line_through {
            0.5
        } else {
            1.
        },
        button_opacity: if day.disabled { 0.5 } else { 1. },
        line_through: day.line_through,
    }
}

/// The muted band of a range end and the muted background of today.
fn cell_look(day: DayState, theme: &Theme) -> (Option<Hsla>, Corners<Pixels>) {
    let radius = theme.radius_md;
    let zero = px(0.);
    let corners = |left: Pixels, right: Pixels| Corners {
        top_left: left,
        bottom_left: left,
        top_right: right,
        bottom_right: right,
    };
    match day.selection {
        DaySelection::RangeStart => (Some(theme.muted), corners(radius, zero)),
        DaySelection::RangeEnd => (Some(theme.muted), corners(zero, radius)),
        DaySelection::RangeStartEnd => (Some(theme.muted), Corners::all(radius)),
        DaySelection::None if day.today => (Some(theme.muted), Corners::all(radius)),
        _ if day.today => (Some(theme.muted), Corners::all(zero)),
        _ => (None, Corners::all(zero)),
    }
}

/// The background, text color and corners of the day button.
fn button_look(day: DayState, theme: &Theme) -> (Option<Hsla>, Hsla, Corners<Pixels>) {
    match day.selection {
        DaySelection::None => {
            let muted = day.outside || day.disabled;
            let foreground = if muted {
                theme.muted_foreground
            } else {
                theme.foreground
            };
            (None, foreground, Corners::all(theme.radius_lg))
        }
        DaySelection::Single => (
            Some(theme.primary),
            theme.primary_foreground,
            Corners::all(theme.radius_lg),
        ),
        DaySelection::RangeMiddle => (Some(theme.muted), theme.foreground, Corners::all(px(0.))),
        DaySelection::RangeStart | DaySelection::RangeEnd | DaySelection::RangeStartEnd => (
            Some(theme.primary),
            theme.primary_foreground,
            Corners::all(theme.radius_md),
        ),
    }
}

/// A selected button in the Sunday column gets rounded left corners, in the Saturday column
/// rounded right corners.
fn row_edge_corners(corners: Corners<Pixels>, day: DayState, radius: Pixels) -> Corners<Pixels> {
    if day.selection == DaySelection::None {
        return corners;
    }
    match day.column {
        0 => Corners {
            top_left: radius,
            bottom_left: radius,
            ..corners
        },
        6 => Corners {
            top_right: radius,
            bottom_right: radius,
            ..corners
        },
        _ => corners,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn state(selection: DaySelection, column: usize) -> DayState {
        DayState {
            selection,
            today: false,
            outside: false,
            disabled: false,
            line_through: false,
            column,
        }
    }

    fn sides(left: f32, right: f32) -> Corners<Pixels> {
        Corners {
            top_left: px(left),
            bottom_left: px(left),
            top_right: px(right),
            bottom_right: px(right),
        }
    }

    #[test]
    fn setters_store_values() {
        let day = date(2026, 1, 21);
        let calendar = Calendar::new()
            .id("calendar")
            .mode(CalendarMode::Range)
            .selected(Some(day))
            .on_select(|_, _, _| {})
            .selected_range(Some(DateRange { from: day, to: day }))
            .on_select_range(|_, _, _| {})
            .month(day)
            .default_month(day)
            .on_month_change(|_, _, _| {})
            .number_of_months(0)
            .caption_layout(CalendarCaptionLayout::Dropdown)
            .format_month_dropdown(|_| "M".into())
            .fixed_weeks(true)
            .show_week_number(true)
            .disabled_dates([day])
            .line_through_dates([day])
            .day_text(|day| (!day.outside).then(|| "$100".into()))
            .cell_size(px(40.))
            .today(day)
            .p_0();
        assert_eq!(calendar.id, ElementId::Name("calendar".into()));
        assert_eq!(calendar.mode, CalendarMode::Range);
        assert_eq!(calendar.selected, Some(day));
        assert!(calendar.on_select.is_some());
        assert_eq!(
            calendar.selected_range,
            Some(DateRange { from: day, to: day })
        );
        assert!(calendar.on_select_range.is_some());
        assert_eq!(calendar.month, Some(day));
        assert_eq!(calendar.default_month, Some(day));
        assert!(calendar.on_month_change.is_some());
        assert_eq!(calendar.number_of_months, 1);
        assert_eq!(calendar.caption_layout, CalendarCaptionLayout::Dropdown);
        assert!(calendar.format_month_dropdown.is_some());
        assert!(calendar.fixed_weeks);
        assert!(calendar.show_week_number);
        assert!(calendar.disabled_dates.contains(&day));
        assert!(calendar.line_through_dates.contains(&day));
        let text = calendar.day_text.as_ref().unwrap();
        assert_eq!(
            text(CalendarDay {
                date: day,
                outside: false
            }),
            Some("$100".into())
        );
        assert_eq!(
            text(CalendarDay {
                date: day,
                outside: true
            }),
            None
        );
        assert_eq!(calendar.cell_size, px(40.));
        assert_eq!(calendar.today, Some(day));
        assert!(calendar.style.padding.top.is_some());
    }

    #[test]
    fn defaults() {
        let calendar = Calendar::new();
        assert_eq!(calendar.mode, CalendarMode::Single);
        assert_eq!(calendar.selected, None);
        assert_eq!(calendar.selected_range, None);
        assert_eq!(calendar.month, None);
        assert_eq!(calendar.default_month, None);
        assert_eq!(calendar.number_of_months, 1);
        assert_eq!(calendar.caption_layout, CalendarCaptionLayout::Label);
        assert!(!calendar.fixed_weeks);
        assert!(!calendar.show_week_number);
        assert!(calendar.disabled_dates.is_empty());
        assert!(calendar.day_text.is_none());
        assert_eq!(calendar.cell_size, px(28.));
        assert_eq!(calendar.today, None);
    }

    #[test]
    fn id_defaults_to_call_site() {
        assert_ne!(Calendar::new().id, Calendar::new().id);
    }

    #[test]
    fn caption_label_shows_month_and_year() {
        assert_eq!(
            caption_label(date(2026, 1, 15)),
            SharedString::from("January 2026")
        );
    }

    #[test]
    fn month_options_use_the_formatter() {
        let short = month_options(2026, None);
        assert_eq!(short.len(), 12);
        assert_eq!(short[0], (1, "Jan".into()));
        assert_eq!(short[11], (12, "Dec".into()));
        let long: &MonthFormat = &|month| month.format("%B").to_string().into();
        assert_eq!(month_options(2026, Some(long))[0], (1, "January".into()));
    }

    #[test]
    fn choosing_month_or_year_moves_the_first_month() {
        let caption = date(2026, 5, 1);
        assert_eq!(chosen_month(caption, 0, 3, 2026), date(2026, 3, 1));
        assert_eq!(chosen_month(caption, 1, 3, 2026), date(2026, 2, 1));
        assert_eq!(chosen_month(caption, 0, 5, 2020), date(2020, 5, 1));
    }

    #[test]
    fn day_style_matches_nova_selection_classes() {
        let theme = Theme::light();
        let (md, lg) = (theme.radius_md, theme.radius_lg);
        let single = day_style(state(DaySelection::Single, 3), &theme);
        assert_eq!(single.background, Some(theme.primary));
        assert_eq!(single.foreground, theme.primary_foreground);
        assert_eq!(single.corners, Corners::all(lg));
        assert_eq!(single.cell_background, None);
        assert_eq!(single.hover_background, None);

        let start = day_style(state(DaySelection::RangeStart, 3), &theme);
        assert_eq!(start.cell_background, Some(theme.muted));
        assert_eq!(start.cell_corners, sides(md.into(), 0.));
        assert_eq!(start.background, Some(theme.primary));
        assert_eq!(start.corners, Corners::all(md));

        let end = day_style(state(DaySelection::RangeEnd, 3), &theme);
        assert_eq!(end.cell_corners, sides(0., md.into()));
        let both = day_style(state(DaySelection::RangeStartEnd, 3), &theme);
        assert_eq!(both.cell_corners, Corners::all(md));

        let middle = |column| day_style(state(DaySelection::RangeMiddle, column), &theme);
        assert_eq!(middle(3).background, Some(theme.muted));
        assert_eq!(middle(3).foreground, theme.foreground);
        assert_eq!(middle(3).corners, Corners::all(px(0.)));
        assert_eq!(middle(0).corners, sides(md.into(), 0.));
        assert_eq!(middle(6).corners, sides(0., md.into()));

        let idle = day_style(state(DaySelection::None, 3), &theme);
        assert_eq!(idle.background, None);
        assert_eq!(idle.foreground, theme.foreground);
        assert_eq!(idle.corners, Corners::all(lg));
        assert_eq!(idle.hover_background, Some(theme.muted));

        let disabled = DayState {
            disabled: true,
            ..state(DaySelection::None, 3)
        };
        assert_eq!(day_style(disabled, &theme).hover_background, None);
        assert_eq!(day_style(disabled, &theme).opacity, 0.5);
        assert_eq!(day_style(disabled, &theme).button_opacity, 0.5);
        assert_eq!(idle.button_opacity, 1.);
        assert_eq!(
            day_style(disabled, &theme).foreground,
            theme.muted_foreground
        );

        let dark = Theme::dark();
        assert_eq!(
            day_style(state(DaySelection::None, 3), &dark).hover_background,
            Some(dark.muted.opacity(0.5))
        );
    }

    #[test]
    fn day_style_marks_today() {
        let theme = Theme::light();
        let today = |selection| DayState {
            today: true,
            ..state(selection, 3)
        };
        let idle = day_style(today(DaySelection::None), &theme);
        assert_eq!(idle.cell_background, Some(theme.muted));
        assert_eq!(idle.cell_corners, Corners::all(theme.radius_md));
        let selected = day_style(today(DaySelection::Single), &theme);
        assert_eq!(selected.cell_background, Some(theme.muted));
        assert_eq!(selected.cell_corners, Corners::all(px(0.)));
        let start = day_style(today(DaySelection::RangeStart), &theme);
        assert_eq!(start.cell_corners, sides(theme.radius_md.into(), 0.));
    }

    #[test]
    fn day_style_mutes_outside_days() {
        let theme = Theme::light();
        let outside = |selection| DayState {
            outside: true,
            ..state(selection, 3)
        };
        assert_eq!(
            day_style(outside(DaySelection::None), &theme).foreground,
            theme.muted_foreground
        );
        assert_eq!(
            day_style(outside(DaySelection::Single), &theme).foreground,
            theme.primary_foreground
        );
    }

    #[test]
    fn day_style_draws_line_through_in_an_opaque_cell() {
        let theme = Theme::light();
        let booked = DayState {
            disabled: true,
            line_through: true,
            ..state(DaySelection::None, 3)
        };
        let style = day_style(booked, &theme);
        assert!(style.line_through);
        assert_eq!(style.opacity, 1.);
        assert_eq!(style.button_opacity, 0.5);
    }
}
