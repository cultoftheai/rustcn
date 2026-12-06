---
title: Hover Card
description: For sighted users to preview content available behind a link.
---

<ComponentPreview name="hover_card_demo" height="320" />

## Usage

```rust
use rustcn::{Button, ButtonVariant, HoverCard};
```

```rust
markup! {
    <HoverCard trigger=<Button variant={ButtonVariant::Link}>"Hover"</Button>>
        "The React Framework – created and maintained by @vercel."
    </HoverCard>
}
```

## Composition

Use the `trigger` attribute for the element that opens the card, and children for the content of the card. Style attributes style the card.

```rust
HoverCard::new()
    .trigger(Button::new().variant(ButtonVariant::Link).child("Hover"))
    .child("The React Framework – created and maintained by @vercel.")
```

## Trigger Delays

Use `delay` and `close_delay` to control when the card opens and closes.

```rust
markup! {
    <HoverCard
        delay={Duration::from_millis(100)}
        close_delay={Duration::from_millis(200)}
        trigger="Hover"
    >
        "Content"
    </HoverCard>
}
```

## Positioning

Use the `side` and `align` attributes to control placement.

```rust
markup! {
    <HoverCard side={HoverCardSide::Top} align={HoverCardAlign::Start} trigger="Hover">
        "Content"
    </HoverCard>
}
```

## Sides

Use the `side` attribute to open the card on the left, top, bottom or right of the trigger.

<ComponentPreview name="hover_card_sides" height="352" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | call site |
| `trigger` | `impl IntoElement` | - |
| `delay` | `Duration` | `600ms` |
| `close_delay` | `Duration` | `300ms` |
| `side` | `HoverCardSide::Top \| Bottom \| Left \| Right` | `Bottom` |
| `align` | `HoverCardAlign::Start \| Center \| End` | `Center` |
| `side_offset` | `Pixels` | `px(4.)` |
| `align_offset` | `Pixels` | `px(4.)` |

The children are the content of the card, and the style attributes style the card.
