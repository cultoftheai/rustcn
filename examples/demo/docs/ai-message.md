---
title: Message
description: One turn. The person's message, and the agent's reply with its actions.
group: ai-elements
---

<ComponentPreview name="message_pattern" compact />

Use Message for one turn in a thread. The person's text is a `Bubble` on a `Message` with `align={MessageAlign::End}`. The agent's reply is markdown on a `Message`, with actions under it. A thread of these turns is Chat.

## Usage

```rust
use rustcn::{Bubble, BubbleAlign, BubbleContent, BubbleVariant, Button, ButtonSize, ButtonVariant, Icon, IconName, Message, MessageAlign};
```

```rust
markup! {
    <div flex flex_col gap_8>
        <Message align={MessageAlign::End}>
            <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                <BubbleContent>"How do I add a settings dialog?"</BubbleContent>
            </Bubble>
        </Message>
        <Message>
            <div flex flex_col w_full gap_2>
                "Install Dialog, then open it from the gear button."
                <div flex items_center>
                    <Button variant={ButtonVariant::Ghost} size={ButtonSize::IconSmall}>
                        {Icon::new(IconName::Copy)}
                    </Button>
                </div>
            </div>
        </Message>
    </div>
}
```

See the Message component page.

## Actions

Put actions in a row under the message content, inside the same column, with `gap_2` above it. The column follows the message alignment, so on the person's turn the actions sit on the right. Use ghost icon buttons (`variant={ButtonVariant::Ghost}`, `size={ButtonSize::IconSmall}`) with a `Tooltip` for each.

- Copy writes the reply to the clipboard and swaps to a check for two seconds.
- Good response and Bad response are toggles: fill the icon of the pressed one with `Icon::filled`.
- Retry runs the turn again.
- Edit on the person's turn puts the text back in the field.

## Markdown

The reply is markdown. rustcn has no markdown renderer: build the paragraphs with `StyledText`, and render fenced code with a `CodeBlock` with `line_numbers=true` and a `CodeBlockCopyButton`, so code in the reply gets line numbers and a copy button.
