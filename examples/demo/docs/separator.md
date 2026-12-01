---
title: Separator
description: Visually or semantically separates content.
---

<ComponentPreview name="separator_demo" />

## Usage

```rust
use rustcn::Separator;
```

```rust
markup! { <Separator /> }
```

## Vertical

Use `orientation={SeparatorOrientation::Vertical}` for a vertical separator.

<ComponentPreview name="separator_vertical" />

## Menu

Vertical separators between menu items with descriptions.

<ComponentPreview name="separator_menu" />

## List

Horizontal separators between list items.

<ComponentPreview name="separator_list" />

## API Reference

The `Separator` component takes the style attributes, such as `h`, `w`, `bg` and `my_4`.

| Attribute | Type | Default |
| --- | --- | --- |
| `orientation` | `SeparatorOrientation::Horizontal \| Vertical` | `Horizontal` |
