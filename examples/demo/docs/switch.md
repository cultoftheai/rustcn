---
title: Switch
description: A control that allows the user to toggle between checked and not checked.
---

<ComponentPreview name="switch_demo" />

## Usage

```rust
use rustcn::Switch;
```

```rust
markup! {
    <Switch checked={self.checked} on_change={...} />
}
```

## Description

<ComponentPreview name="switch_description" />

## Choice Card

Card-style selection where the whole card is clickable: a click anywhere on the card toggles its switch.

<ComponentPreview name="switch_choice_card" />

## Disabled

Add the `disabled` attribute to the `Switch` component to disable the switch. Add the `disabled` attribute to its `Label` for styling.

<ComponentPreview name="switch_disabled" />

## Invalid

Add the `invalid` attribute to the `Switch` component to indicate an invalid state. Show the label in the `destructive` color of the theme for styling.

<ComponentPreview name="switch_invalid" />

## Size

Use the `size` attribute to change the size of the switch.

<ComponentPreview name="switch_sizes" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `checked` | `bool` | `false` |
| `on_change` | `impl Fn(bool, &mut Window, &mut App) + 'static` | - |
| `size` | `SwitchSize::Small \| Default` | `Default` |
| `disabled` | `bool` | `false` |
| `invalid` | `bool` | `false` |
| `id` | `impl Into<ElementId>` | The call site |
