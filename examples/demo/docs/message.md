---
title: Message
description: Displays a message in a conversation, with optional avatar, header, footer, and alignment.
---

<ComponentPreview name="message_demo" compact theme="blue" />

The `Message` component lays out a single message in a conversation. It handles the avatar, alignment, header, and footer around the message surface.

For AI apps, you can render reasoning steps, tool calls and assistant messages using the `Message` component.

## Usage

```rust
use rustcn::{Avatar, Bubble, BubbleContent, Message};
```

```rust
markup! {
    <Message avatar=<Avatar image="images/shadcn.jpg" fallback="CN" />>
        <Bubble>
            <BubbleContent>"How can I help you today?"</BubbleContent>
        </Bubble>
    </Message>
}
```

## Composition

`Message` owns the row layout: the avatar, the alignment, the header and the footer. Render the visible message surface inside it with `Bubble`. A `Message` takes its avatar in the `avatar` attribute, a header in `header`, a footer in `footer`, and the message surface as children. Use `MessageGroup` to stack consecutive messages from the same sender.

For the scroll container around a conversation, use `MessageScroller`.

```rust
MessageGroup::new()
    .child(
        Message::new()
            .avatar(div())
            .child(Bubble::new().child(BubbleContent::new().child("..."))),
    )
    .child(
        Message::new()
            .avatar(Avatar::new().fallback("CN"))
            .header("Olivia")
            .child(Bubble::new().child(BubbleContent::new().child("...")))
            .footer("Delivered"),
    )
```

## Features

Start and end alignment for sender and receiver rows with the `align` attribute. An avatar slot that anchors to the bottom of the message and stays clear of the footer. Header and footer slots for sender names, status, and message actions. The footer follows the message side, so actions stay aligned on `MessageAlign::End` rows. A group wrapper for stacking consecutive messages from the same sender. Customizable styling through the `Styled` attributes of `Message` and `MessageGroup`.

## Avatar

Use the `avatar` attribute to render an avatar next to the message. Set `align={MessageAlign::End}` on the message to align the avatar to the end of the message.

<ComponentPreview name="message_avatar" compact theme="blue" />

| align | Description |
| --- | --- |
| `MessageAlign::Start` | Align the message to the start of the conversation. |
| `MessageAlign::End` | Align the message to the end of the conversation. |

A `Bubble` does not read the `align` of its message: set `align={BubbleAlign::End}` on the bubbles of an end message.

## Group

Use `MessageGroup` to stack consecutive messages from the same sender. Pass an empty `div()` as the `avatar` of the earlier messages to keep them aligned with the avatar on the last one.

<ComponentPreview name="message_group" compact theme="blue" />

## Header and Footer

Use the `header` attribute for a sender name and the `footer` attribute for metadata such as a delivery or read status.

<ComponentPreview name="message_header_footer" compact theme="blue" />

## Actions

Place message-level actions in the `footer`, such as copy, retry, or feedback buttons.

<ComponentPreview name="message_actions" compact theme="blue" />

## Attachment

<ComponentPreview name="message_attachment" compact theme="blue" />

## API Reference

`Message` and `MessageGroup` also take the `Styled` attributes.

| Attribute | Type | Default |
| --- | --- | --- |
| `Message::align` | `MessageAlign::Start \| End` | `Start` |
| `Message::avatar` | `impl IntoElement` | - |
| `Message::header` | `impl IntoElement` | - |
| `Message::footer` | `impl IntoElement` | - |
| `Message::child` | `impl IntoElement` | - |
| `MessageGroup::child` | `impl IntoElement` | - |
