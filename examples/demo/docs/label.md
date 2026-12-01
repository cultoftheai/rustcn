---
title: Label
description: Renders an accessible label associated with controls.
---

<ComponentPreview name="label_demo" />

## Usage

```rust
use rustcn::Label;
```

```rust
markup! { <Label>"Your email address"</Label> }
```

## API Reference

The `Label` component takes the style attributes, such as `font_weight` and `text_color`, and any children.

| Attribute | Type | Default |
| --- | --- | --- |
| `disabled` | `bool` | `false` |
| `on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `id` | `impl Into<ElementId>` | The call site. |

Use `on_click` to activate the control the label names, like `htmlFor` on the web.
