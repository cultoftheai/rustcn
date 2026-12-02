---
title: Popover
description: Displays rich content in a portal, triggered by a button.
---

<ComponentPreview name="popover_demo" />

## Usage

```rust
use rustcn::{
    Button, ButtonVariant, Popover, PopoverContent, PopoverDescription,
    PopoverHeader, PopoverTitle,
};
```

```rust
markup! {
    <Popover
        open={self.open}
        on_open_change={...}
        trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open Popover"</Button>
    >
        <PopoverContent>
            <PopoverHeader>
                <PopoverTitle>"Title"</PopoverTitle>
                <PopoverDescription>"Description text here."</PopoverDescription>
            </PopoverHeader>
        </PopoverContent>
    </Popover>
}
```

## Composition

Use the following composition to build a `Popover`: a `Popover` takes its button in the `trigger` attribute and one `PopoverContent` child. The content holds any elements, usually a `PopoverHeader` with a `PopoverTitle` and a `PopoverDescription`. The popover is controlled: keep `open` in your view, set it in `on_open_change`, and pass it to `expanded` of the trigger button.

```rust
Popover::new()
    .open(self.open)
    .on_open_change(...)
    .trigger(Button::new().variant(ButtonVariant::Outline).child("Open Popover"))
    .child(
        PopoverContent::new().child(
            PopoverHeader::new()
                .child(PopoverTitle::new().child("Title"))
                .child(PopoverDescription::new().child("Description text here.")),
        ),
    )
```

## Basic

A simple popover with a header, title, and description.

<ComponentPreview name="popover_basic" />

## Align

Use the `align` attribute on `PopoverContent` to control the horizontal alignment.

<ComponentPreview name="popover_alignments" />

## With Form

A popover with form fields inside.

<ComponentPreview name="popover_form" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Popover::id` | `impl Into<ElementId>` | call site |
| `Popover::open` | `bool` | `false` |
| `Popover::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `Popover::trigger` | `impl IntoElement` | - |
| `Popover::child` | `PopoverContent` | - |
| `PopoverContent::side` | `PopoverSide::Top \| Right \| Bottom \| Left` | `Bottom` |
| `PopoverContent::align` | `PopoverAlign::Start \| Center \| End` | `Center` |
| `PopoverContent::side_offset` | `Pixels` | `px(4.)` |
| `PopoverContent::align_offset` | `Pixels` | `px(0.)` |
| `Button::expanded` | `bool` | `false` |

The children of `PopoverContent`, `PopoverHeader`, `PopoverTitle` and `PopoverDescription` are their content, and their style attributes style them. A click outside or Escape closes an open popover.
