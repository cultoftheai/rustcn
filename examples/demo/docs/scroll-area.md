---
title: Scroll Area
description: Augments native scroll functionality for custom, cross-browser styling.
---

<ComponentPreview name="scroll_area_demo" />

## Usage

```rust
use rustcn::ScrollArea;
```

```rust
markup! {
    <ScrollArea h={px(200.)} w={px(350.)} rounded={cx.theme().radius_md} border_1 border_color={cx.theme().border} p_4>
        "Your scrollable content here."
    </ScrollArea>
}
```

## Composition

A `ScrollArea` holds its content as children. It always has a vertical scrollbar. Set `horizontal_scrollbar` to add the horizontal one. A scrollbar shows only when the content overflows on its axis.

```rust
ScrollArea::new().horizontal_scrollbar(true).child(content)
```

## Horizontal

Use `horizontal_scrollbar=true` for horizontal scrolling.

<ComponentPreview name="scroll_area_horizontal_demo" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | call site |
| `horizontal_scrollbar` | `bool` | `false` |
| `child` | `impl IntoElement` | - |
| `children` | `impl IntoIterator<Item = impl IntoElement>` | - |
