---
title: Badge
description: Displays a badge or a component that looks like a badge.
---

<ComponentPreview name="badge_demo" />

## Usage

```rust
use rustcn::{Badge, BadgeVariant};
```

```rust
markup! {
    <Badge variant={BadgeVariant::Outline}>"Badge"</Badge>
}
```

## Variants

Use the `variant` attribute to change the variant of the badge.

<ComponentPreview name="badge_variants" />

## With Icon

You can render an icon inside the badge. Use the `icon_start` attribute to render the icon on the left and `icon_end` to render the icon on the right.

<ComponentPreview name="badge_icon" />

## With Spinner

You can render a spinner inside the badge. Use the `spinner_start` attribute to render the spinner on the left and `spinner_end` to render it on the right.

<ComponentPreview name="badge_spinner" />

## Link

Use the `on_click` attribute to make the badge act as a link.

<ComponentPreview name="badge_link" />

## Custom Colors

You can customize the colors of a badge with the `bg` and `text_color` attributes.

<ComponentPreview name="badge_colors" />

## API Reference

The `Badge` component displays a badge or a component that looks like a badge.

| Attribute | Type | Default |
| --- | --- | --- |
| `variant` | `BadgeVariant::Default \| Secondary \| Destructive \| Outline \| Ghost \| Link` | `Default` |
| `icon_start` | `IconName` | - |
| `icon_end` | `IconName` | - |
| `spinner_start` | `Spinner` | - |
| `spinner_end` | `Spinner` | - |
| `on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `id` | `impl Into<ElementId>` | The call site |
