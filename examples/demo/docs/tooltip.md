---
title: Tooltip
description: A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.
---

<ComponentPreview name="tooltip_demo" />

## Usage

```rust
use rustcn::Tooltip;
```

```rust
markup! {
    <Tooltip trigger="Hover">"Add to library"</Tooltip>
}
```

## Composition

Use the `trigger` attribute for the element that opens the tooltip, and children for the content of the tooltip. Style attributes style the tooltip.

```rust
Tooltip::new()
    .trigger(Button::new().variant(ButtonVariant::Outline).child("Hover"))
    .child("Add to library")
```

## Side

Use the `side` attribute to change the position of the tooltip.

<ComponentPreview name="tooltip_sides" />

## With Keyboard Shortcut

<ComponentPreview name="tooltip_keyboard" />

## Disabled Button

Show a tooltip on a disabled button by passing it as the trigger.

<ComponentPreview name="tooltip_disabled" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | call site |
| `trigger` | `impl IntoElement` | - |
| `delay` | `Duration` | `0ms` |
| `side` | `TooltipSide::Top \| Bottom \| Left \| Right` | `Top` |
| `align` | `TooltipAlign::Start \| Center \| End` | `Center` |
| `side_offset` | `Pixels` | `px(4.)` |
| `align_offset` | `Pixels` | `px(0.)` |
| `has_kbd` | `bool` | `false` |

The children are the content of the tooltip, and the style attributes style the tooltip.
