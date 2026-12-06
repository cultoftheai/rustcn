---
title: Chat
description: The thread. Message Scroller keeps your place while the reply streams.
group: ai-elements
---

<ComponentPreview name="chat_demo" compact padding="64 40 32" theme="blue" />

Chat is the thread of a conversation with the agent. Each turn is a `Message` inside `MessageScroller`. The person's message is the scroll anchor, so a new question settles near the top and the reply streams in under it. The field is a Prompt Input.

## Usage

```rust
use rustcn::{Bubble, BubbleAlign, BubbleContent, BubbleVariant, Message, MessageAlign, MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerState};
```

```rust
let state = cx.new(|_| MessageScrollerState::new().auto_scroll(true));

markup! {
    <MessageScroller state={&state}>
        <MessageScrollerContent>
            <MessageScrollerItem message_id={id} scroll_anchor=true>
                <Message align={MessageAlign::End}>
                    <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                        <BubbleContent>{text}</BubbleContent>
                    </Bubble>
                </Message>
            </MessageScrollerItem>
        </MessageScrollerContent>
        <MessageScrollerButton />
    </MessageScroller>
}
```

`scroll_anchor` goes on the person's turn. `auto_scroll` follows the reply while the person stays at the live edge.

See Message Scroller.
