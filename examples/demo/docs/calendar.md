---
title: Calendar
description: A calendar component that allows users to select a date or a range of dates.
---

<ComponentPreview name="calendar_demo" />

## Usage

```rust
use rustcn::Calendar;
```

```rust
markup! {
    <Calendar
        selected={self.date}
        on_select={move |date, _, cx| entity.update(cx, |this, cx| {
            this.date = date;
            cx.notify();
        })}
        rounded={cx.theme().radius_lg}
        border_1
        border_color={cx.theme().border}
    />
}
```

Dates are `chrono::NaiveDate` values. Inside a `Card`, pass `bg={transparent_black()}` to show the card background.

## Date Picker

You can use the `Calendar` component to build a date picker. See the Date Picker page for more information.

## Basic

A basic calendar component. We used `rounded`, `border_1` and `border_color` to style the calendar.

<ComponentPreview name="calendar_basic" />

## Range Calendar

Use `mode={CalendarMode::Range}` to enable range selection.

<ComponentPreview name="calendar_range" />

## Month and Year Selector

Use `caption_layout={CalendarCaptionLayout::Dropdown}` to show month and year dropdowns.

<ComponentPreview name="calendar_caption" />

## Presets

<ComponentPreview name="calendar_presets" />

## Booked dates

<ComponentPreview name="calendar_booked_dates" />

## Custom Cell Size

<ComponentPreview name="calendar_custom_days" />

You can customize the size of calendar cells using the `cell_size` attribute.

```rust
markup! {
    <Calendar
        selected={self.date}
        on_select={...}
        cell_size={px(44.)}
        rounded={cx.theme().radius_lg}
        border_1
        border_color={cx.theme().border}
    />
}
```

## Week Numbers

Use `show_week_number` to show week numbers.

<ComponentPreview name="calendar_week_numbers" />

## API Reference

`Calendar` also takes the style attributes, for example `p_0` or `bg={transparent_black()}`.

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | The call site |
| `mode` | `CalendarMode::Single \| Range` | `Single` |
| `selected` | `Option<NaiveDate>` | `None` |
| `on_select` | `Fn(Option<NaiveDate>, &mut Window, &mut App)` | - |
| `selected_range` | `Option<DateRange>` | `None` |
| `on_select_range` | `Fn(Option<DateRange>, &mut Window, &mut App)` | - |
| `month` | `NaiveDate` | - |
| `default_month` | `NaiveDate` | The month of today |
| `on_month_change` | `Fn(NaiveDate, &mut Window, &mut App)` | - |
| `number_of_months` | `usize` | `1` |
| `caption_layout` | `CalendarCaptionLayout::Label \| Dropdown` | `Label` |
| `format_month_dropdown` | `Fn(NaiveDate) -> SharedString` | The short month name |
| `fixed_weeks` | `bool` | `false` |
| `show_week_number` | `bool` | `false` |
| `disabled_dates` | `impl IntoIterator<Item = NaiveDate>` | empty |
| `line_through_dates` | `impl IntoIterator<Item = NaiveDate>` | empty |
| `day_text` | `Fn(CalendarDay) -> Option<SharedString>` | - |
| `cell_size` | `Pixels` | `px(28.)` |
| `today` | `NaiveDate` | The local date |
