---
title: Button
description: Displays a button or a component that looks like a button.
---

<ComponentPreview name="button_demo" />

## Usage

```rust
use rustcn::{Button, ButtonVariant};
```

```rust
markup! {
    <Button variant={ButtonVariant::Outline}>"Button"</Button>
}
```

## Cursor

Buttons use the default arrow cursor, like native desktop buttons and Tailwind v4. Add the `cursor_pointer` attribute to show the pointing hand.

## Size

Use the `size` attribute to change the size of the button.

<ComponentPreview name="button_size" />

## Default

<ComponentPreview name="button_default" />

## Outline

<ComponentPreview name="button_outline" />

## Secondary

<ComponentPreview name="button_secondary" />

## Ghost

<ComponentPreview name="button_ghost" />

## Destructive

<ComponentPreview name="button_destructive" />

## Link

<ComponentPreview name="button_link" />

## Icon

<ComponentPreview name="button_icon" />

## With Icon

Use the `icon_start` or `icon_end` attribute to add an icon with the correct spacing.

<ComponentPreview name="button_with_icon" />

## Rounded

Use the `rounded_full` attribute to make the button rounded.

<ComponentPreview name="button_rounded" />

## Spinner

Render a `Spinner` inside the button to show a loading state. Use the `spinner_start` or `spinner_end` attribute for the correct spacing.

<ComponentPreview name="button_spinner" />

## Button Group

To create a button group, use the `ButtonGroup` component. See the Button Group page for more details.

```rust
markup! {
    <ButtonGroup>
        <Button variant={ButtonVariant::Outline}>"Archive"</Button>
        <Button variant={ButtonVariant::Outline}>"Report"</Button>
    </ButtonGroup>
}
```

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `variant` | `ButtonVariant::Primary \| Secondary \| Destructive \| Outline \| Ghost \| Link` | `Primary` |
| `size` | `ButtonSize::ExtraSmall \| Small \| Medium \| Large \| IconExtraSmall \| IconSmall \| Icon \| IconLarge` | `Medium` |
| `disabled` | `bool` | `false` |
| `on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `icon_start` | `IconName` | - |
| `icon_end` | `IconName` | - |
| `spinner_start` | `Spinner` | - |
| `spinner_end` | `Spinner` | - |
| `id` | `impl Into<ElementId>` | The call site |
