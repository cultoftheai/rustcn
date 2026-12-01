---
title: Toggle
description: A two-state button that can be either on or off.
---

<ComponentPreview name="toggle_demo" />

## Usage

```rust
use rustcn::Toggle;
```

```rust
markup! {
    <Toggle pressed={self.pressed} on_change={...}>"Toggle"</Toggle>
}
```

## Outline

Use `variant={ToggleVariant::Outline}` for an outline style.

<ComponentPreview name="toggle_outline" />

## With Text

<ComponentPreview name="toggle_text" />

## Size

Use the `size` attribute to change the size of the toggle.

<ComponentPreview name="toggle_sizes" />

## Disabled

<ComponentPreview name="toggle_disabled" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `variant` | `ToggleVariant::Default \| Outline` | `Default` |
| `size` | `ToggleSize::Small \| Default \| Large` | `Default` |
| `pressed` | `bool` | `false` |
| `on_change` | `impl Fn(bool, &mut Window, &mut App) + 'static` | - |
| `disabled` | `bool` | `false` |
| `icon` | `IconName \| Icon` | - |
| `id` | `impl Into<ElementId>` | The call site |
