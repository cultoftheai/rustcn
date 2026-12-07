---
title: Date Picker
description: A date picker component with range and presets.
---

<ComponentPreview name="date_picker_demo" />

## Usage

```rust
use rustcn::{Button, ButtonVariant, Calendar, Popover, PopoverAlign, PopoverContent};
```

```rust
markup! {
    <Popover
        open={self.open}
        on_open_change={...}
        trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>{label}</Button>
    >
        <PopoverContent w_auto p_0 align={PopoverAlign::Start}>
            <Calendar selected={self.date} on_select={...} bg={transparent_black()} />
        </PopoverContent>
    </Popover>
}
```

Dates are `chrono::NaiveDate` values.

## Composition

A date picker is built from `Popover` and `Calendar`; there is no `DatePicker` component. Put a `Button` in the `trigger` attribute of the `Popover` and a `Calendar` in its `PopoverContent`. Both are controlled: keep `open` and the date in your view.

```rust
Popover::new()
    .open(self.open)
    .on_open_change(...)
    .trigger(Button::new().variant(ButtonVariant::Outline).child("Pick a date"))
    .child(
        PopoverContent::new()
            .w_auto()
            .p_0()
            .align(PopoverAlign::Start)
            .child(Calendar::new().selected(self.date).on_select(...)),
    )
```

## Basic

A basic date picker component.

<ComponentPreview name="date_picker_basic" />

## Range Picker

A date picker component for selecting a range of dates.

<ComponentPreview name="date_picker_range" />

## Date of Birth

A date picker component for selecting a date of birth. This component includes a dropdown caption layout for date and month selection.

<ComponentPreview name="date_picker_dob" />

## Input

A date picker component with an input field for selecting a date.

<ComponentPreview name="date_picker_input" />

## API Reference

The date picker has no attributes of its own. These are the attributes of `Popover`, `PopoverContent`, `Calendar` and `Button` that the examples use. See their pages for the others.

| Attribute | Type | Default |
| --- | --- | --- |
| `Popover::open` | `bool` | `false` |
| `Popover::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `Popover::trigger` | `impl IntoElement` | - |
| `PopoverContent::align` | `PopoverAlign::Start \| Center \| End` | `Center` |
| `Calendar::mode` | `CalendarMode::Single \| Range` | `Single` |
| `Calendar::selected` | `Option<NaiveDate>` | `None` |
| `Calendar::on_select` | `Fn(Option<NaiveDate>, &mut Window, &mut App)` | - |
| `Calendar::selected_range` | `Option<DateRange>` | `None` |
| `Calendar::on_select_range` | `Fn(Option<DateRange>, &mut Window, &mut App)` | - |
| `Calendar::default_month` | `NaiveDate` | the month of today |
| `Calendar::number_of_months` | `usize` | `1` |
| `Calendar::caption_layout` | `CalendarCaptionLayout::Label \| Dropdown` | `Label` |
| `Button::expanded` | `bool` | `false` |
| `Button::icon_start` | `IconName` | - |
| `Button::icon_end` | `IconName` | - |
