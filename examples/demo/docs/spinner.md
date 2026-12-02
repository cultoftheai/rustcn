---
title: Spinner
description: An indicator that can be used to show a loading state.
---

<ComponentPreview name="spinner_demo" />

## Usage

```rust
use rustcn::Spinner;
```

```rust
markup! {
    <Spinner />
}
```

## Customization

You can replace the default spinner icon with any other icon with the `icon` attribute.

<ComponentPreview name="spinner_custom" />

## Size

Use the `size_*` attributes to change the size of the spinner.

<ComponentPreview name="spinner_size" />

## Button

Add a spinner to a button to indicate a loading state. Use the `spinner_start` attribute to place the spinner before the label, or `spinner_end` to place it after the label.

<ComponentPreview name="spinner_button" />

## Badge

Add a spinner to a badge to indicate a loading state. Use the `spinner_start` attribute to place the spinner before the label, or `spinner_end` to place it after the label.

<ComponentPreview name="spinner_badge" />

## Input Group

<ComponentPreview name="spinner_input_group" />

## Empty

<ComponentPreview name="spinner_empty" />

## API Reference

The `Spinner` component takes the style attributes, such as `size_8` and `text_color`.

| Attribute | Type | Default |
| --- | --- | --- |
| `icon` | `IconName` | `IconName::LoaderCircle` |
| `id` | `impl Into<ElementId>` | The call site |
