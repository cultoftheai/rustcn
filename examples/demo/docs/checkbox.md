---
title: Checkbox
description: A control that allows the user to toggle between checked and not checked.
---

<ComponentPreview name="checkbox_demo" />

## Usage

```rust
use rustcn::Checkbox;
```

```rust
markup! {
    <Checkbox checked={self.checked} on_change={...} />
}
```

## Checked State

Use `checked` and `on_change` to control the state. The checkbox does not store it: keep it in your view.

```rust
pub struct Example {
    checked: bool,
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Checkbox
                checked={self.checked}
                on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                    this.checked = checked;
                    cx.notify();
                })}
            />
        }
    }
}
```

## Invalid State

Add the `invalid` attribute to the checkbox and to its `Field` to show the invalid styles.

<ComponentPreview name="checkbox_invalid" />

## Basic

Pair the checkbox with `Field` and `FieldLabel` for proper layout and labeling.

<ComponentPreview name="checkbox_basic" />

## Description

Use `FieldContent` and `FieldDescription` for helper text.

<ComponentPreview name="checkbox_description" />

## Disabled

Use the `disabled` attribute to prevent interaction and add the `disabled` attribute to the `Field` component for disabled styles.

<ComponentPreview name="checkbox_disabled" />

## Group

Use multiple fields to create a checkbox list.

<ComponentPreview name="checkbox_group" />

## Table

<ComponentPreview name="checkbox_table" padding="32" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `checked` | `bool` | `false` |
| `indeterminate` | `bool` | `false` |
| `on_change` | `impl Fn(bool, &mut Window, &mut App) + 'static` | - |
| `disabled` | `bool` | `false` |
| `invalid` | `bool` | `false` |
| `id` | `impl Into<ElementId>` | The call site |

The `Checkbox` component also takes the style attributes.
