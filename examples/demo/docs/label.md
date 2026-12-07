---
title: Label
description: Renders an accessible label associated with controls.
---

<ComponentPreview name="label_demo" />

<Callout>
  For form fields, use the `Field` component which includes built-in label, description, and error handling.
</Callout>

## Usage

```rust
use rustcn::Label;
```

```rust
markup! { <Label>"Your email address"</Label> }
```

## Label in Field

For form fields, use the `Field` component which includes built-in `FieldLabel`, `FieldDescription`, and `FieldError` components.

```rust
markup! {
    <Field>
        <FieldLabel>"Your email address"</FieldLabel>
        <Input />
    </Field>
}
```

<ComponentPreview name="field_demo" />

## API Reference

The `Label` component takes the style attributes, such as `font_weight` and `text_color`, and any children.

| Attribute | Type | Default |
| --- | --- | --- |
| `disabled` | `bool` | `false` |
| `on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `id` | `impl Into<ElementId>` | The call site. |

Use `on_click` to activate the control the label names, like `htmlFor` on the web.
