---
title: Button Group
description: A container that groups related buttons together with consistent styling.
---

<ComponentPreview name="button_group_demo" />

## Usage

```rust
use rustcn::{ButtonGroup, ButtonGroupSeparator, ButtonGroupText};
```

```rust
markup! {
    <ButtonGroup>
        <Button>"Button 1"</Button>
        <Button>"Button 2"</Button>
    </ButtonGroup>
}
```

## Composition

A `ButtonGroup` holds `Button` or `Input` children, `ButtonGroupSeparator` and `ButtonGroupText`. A `Select`, a `DropdownMenu` or a `Popover` joins the group through its trigger, and a nested `ButtonGroup` adds spacing.

## Accessibility

- Every enabled `Button` in a `ButtonGroup` is a tab stop.
- Use Tab to navigate between the buttons in the group, and Enter or Space to press the focused one.

## ButtonGroup vs ToggleGroup

- Use the `ButtonGroup` component when you want to group buttons that perform an action.
- Use the `ToggleGroup` component when you want to group buttons that toggle a state.

## Orientation

Set the `orientation` attribute to change the button group layout.

<ComponentPreview name="button_group_orientation" />

## Size

Control the size of buttons using the `size` attribute on individual buttons.

<ComponentPreview name="button_group_size" />

## Nested

Nest `ButtonGroup` components to create button groups with spacing.

<ComponentPreview name="button_group_nested" />

## Separator

The `ButtonGroupSeparator` component visually divides buttons within a group.

Buttons with variant `ButtonVariant::Outline` do not need a separator since they have a border. For other variants, a separator is recommended to improve the visual hierarchy.

<ComponentPreview name="button_group_separator" />

## Split

Create a split button group by adding two buttons separated by a `ButtonGroupSeparator`.

<ComponentPreview name="button_group_split" />

## Input

Wrap an `Input` component with buttons.

<ComponentPreview name="button_group_input" />

## Input Group

Wrap an `InputGroup` component to create complex input layouts.

<ComponentPreview name="button_group_input_group" />

## Dropdown Menu

Create a split button group with a `DropdownMenu` component.

<ComponentPreview name="button_group_dropdown" />

## Select

Pair with a `Select` component.

<ComponentPreview name="button_group_select" />

## Popover

Use with a `Popover` component.

<ComponentPreview name="button_group_popover" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `ButtonGroup::orientation` | `ButtonGroupOrientation`: `Horizontal \| Vertical` | `Horizontal` |
| `ButtonGroup::child` | `impl IntoElement` | - |
| `ButtonGroupSeparator::orientation` | `SeparatorOrientation`: `Vertical \| Horizontal` | `Vertical` |
| `ButtonGroupText::child` | `impl IntoElement` | - |

Nest multiple button groups to create complex layouts with spacing.

```rust
markup! {
    <ButtonGroup>
        <ButtonGroup>...</ButtonGroup>
        <ButtonGroup>...</ButtonGroup>
    </ButtonGroup>
}
```

Use `ButtonGroupSeparator` to divide two buttons.

```rust
markup! {
    <ButtonGroup>
        <Button>"Button 1"</Button>
        <ButtonGroupSeparator />
        <Button>"Button 2"</Button>
    </ButtonGroup>
}
```

Use `ButtonGroupText` to display text within a button group.

```rust
markup! {
    <ButtonGroup>
        <ButtonGroupText>"Text"</ButtonGroupText>
        <Button>"Button"</Button>
    </ButtonGroup>
}
```
