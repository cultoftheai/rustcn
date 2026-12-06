---
title: Link
description: A text link, underlined while the pointer is over it.
---

<ComponentPreview name="link_demo" />

shadcn has no link component: its blocks style an `a` element with `hover:underline`. GPUI lays text out before it knows which element the pointer is over, so a hover style cannot underline text. `Link` tracks its hover and lays its text out again.

## Usage

```rust
use rustcn::Link;
```

```rust
markup! {
    <Link>"Forgot your password?"</Link>
}
```

## API Reference

Use the `Link` component to show a link. It takes the text color and size of its parent. Style it with `underline` to keep it underlined while the pointer is not over it.

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | The call site |
| `hover_text_color` | `impl Into<Hsla>` | The text color of its parent |
| `on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App)` | `None` |
