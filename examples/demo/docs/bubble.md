---
title: Bubble
description: Displays conversational content in a message bubble. Supports variants, alignment, grouping, reactions, and collapsible content.
---

<ComponentPreview name="bubble_demo" compact theme="blue" />

The `Bubble` component displays framed conversational content. Use it for chat text, short structured output, quoted replies, suggestions, and reactions.

For full-featured chat interfaces, use the `Message` component. `Bubble` is intentionally scoped to the bubble surface. Place avatars, names, timestamps, metadata, and message-level actions in `Message`.

## Usage

```rust
use rustcn::{Bubble, BubbleContent, BubbleReactions};
```

```rust
markup! {
    <Bubble>
        <BubbleContent>
            "I checked the registry output and removed the stale route."
        </BubbleContent>
        <BubbleReactions>
            <div>"👍"</div>
        </BubbleReactions>
    </Bubble>
}
```

## Composition

A `Bubble` holds a `BubbleContent` and an optional `BubbleReactions`. Use `BubbleGroup` to group consecutive bubbles from the same sender.

```rust
BubbleGroup::new()
    .child(Bubble::new().child(BubbleContent::new().child("...")))
    .child(
        Bubble::new()
            .child(BubbleContent::new().child("..."))
            .child(BubbleReactions::new().child("👍")),
    )
```

## Features

- Seven visual variants, from a strong primary bubble to unframed ghost content
- Start and end alignment for sender and receiver bubbles
- Reactions that anchor to the bubble edge with configurable side and alignment
- Bubbles size to their content, up to 80% of the container width
- Clickable content with `on_click` for button bubbles
- Customizable styling through the `Styled` methods on every part

## Variants

Use `variant` to change the visual treatment of the bubble.

<ComponentPreview name="bubble_variants" compact theme="blue" />

| Variant | Description |
| --- | --- |
| `BubbleVariant::Default` | A strong primary bubble, usually for the current user. |
| `BubbleVariant::Secondary` | The standard neutral bubble for conversation content. |
| `BubbleVariant::Muted` | A lower-emphasis bubble for quiet supporting content. |
| `BubbleVariant::Tinted` | A subtle primary-tinted bubble. |
| `BubbleVariant::Outline` | A bordered bubble for secondary or rich content. |
| `BubbleVariant::Ghost` | Unframed content for assistant text or rich content. |
| `BubbleVariant::Destructive` | A destructive bubble for error or failed actions. |

A bubble sizes to its content, up to 80% of the container width. The `Ghost` variant removes the max width so assistant text and rich content can span the full row.

## Alignment

Use `align` on `Bubble` to align the bubble to the start or end of the conversation.

<ComponentPreview name="bubble_alignment" compact theme="blue" />

| align | Description |
| --- | --- |
| `BubbleAlign::Start` | Align the bubble to the start of the conversation. |
| `BubbleAlign::End` | Align the bubble to the end of the conversation. |

When building chat interfaces, set `align` on the `Message` component to place the avatar, header and footer, and set the same `align` on its `Bubble`.

## Bubble Group

Use `BubbleGroup` to group consecutive bubbles from the same sender. Note the `align` attribute should be set on the `Bubble` itself, not the `BubbleGroup`.

```rust
BubbleGroup::new()
    .child(Bubble::new().child(BubbleContent::new().child("...")))
    .child(Bubble::new().child(BubbleContent::new().child("...")))
```

<ComponentPreview name="bubble_group_demo" compact theme="blue" />

## Links and Buttons

You can turn a bubble into a button with the `on_click` attribute of `BubbleContent`.

<ComponentPreview name="bubble_link_button" compact theme="blue" />

```rust
markup! {
    <Bubble variant={BubbleVariant::Muted}>
        <BubbleContent on_click={|_, _, _| {}}>"Click here"</BubbleContent>
    </Bubble>
}
```

## Reactions

Use `BubbleReactions` for bubble reactions. You can use it to display reactions or quick action buttons. Use `side` and `align` to position the row: `side={BubbleSide::Top}` anchors it to the upper edge. Reactions overlap the bubble edge, so leave vertical space between rows. The examples below use a larger gap for this reason. A row that holds a button takes `p_0`.

<ComponentPreview name="bubble_reactions" compact theme="blue" />

## Show More / Collapsible

Long bubble content can be composed with `Collapsible` to allow for a show more or show less interaction. Use the `CollapsibleTrigger` component to trigger the collapsible content.

<ComponentPreview name="bubble_collapsible" compact theme="blue" />

## Tooltip

Wrap a bubble in a `Tooltip` to reveal metadata on hover, such as when a message was read.

<ComponentPreview name="bubble_tooltip" compact theme="blue" />

## Popover

Pair a bubble with a `Popover` to surface more information on demand, such as the full error message for a failed action.

<ComponentPreview name="bubble_popover" compact theme="blue" />

## API Reference

Every part also takes the `Styled` attributes, for example `p_0`.

| Attribute | Type | Default |
| --- | --- | --- |
| `Bubble::variant` | `BubbleVariant::Default \| Secondary \| Muted \| Tinted \| Outline \| Ghost \| Destructive` | `Default` |
| `Bubble::align` | `BubbleAlign::Start \| End` | `Start` |
| `Bubble::child` | `BubbleContent \| BubbleReactions` | - |
| `Bubble::children` | `impl IntoIterator<Item = impl Into<BubbleChild>>` | - |
| `BubbleContent::id` | `impl Into<ElementId>` | call site |
| `BubbleContent::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `BubbleContent::child` | `impl IntoElement` | - |
| `BubbleReactions::side` | `BubbleSide::Top \| Bottom` | `Bottom` |
| `BubbleReactions::align` | `BubbleAlign::Start \| End` | `End` |
| `BubbleReactions::child` | `impl IntoElement` | - |
| `BubbleGroup::child` | `impl IntoElement` | - |
