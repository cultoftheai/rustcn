---
title: Message Scroller
description: A chat scroll container that anchors turns, opens saved transcripts, follows streamed responses, loads history without jumping, and jumps to any message.
---

<ComponentPreview name="message_scroller_demo" compact padding="64 40" theme="blue" />

## What Makes a Great Streaming Chat Experience

Building a chat interface used to be simple. You create an inverted list with an input. Type a message, it appends at the bottom. When a reply comes in, the list grows and scrolls. Done.

Streaming breaks that model. Messages arrive in chunks while you may still be reading, scrolling, or looking somewhere else entirely.

Now the challenge is preserving the reader's place while the conversation keeps changing. Get that wrong and the experience feels jumpy: people are pulled to the bottom, lose context, and have to find their way back.

In practice, this comes down to scroll: when to follow, when to hold, and when to let the reader decide. A great streaming chat should:

| Rule | Why |
| --- | --- |
| Move only when the reader asked to move. | If someone is reading, don’t pull them somewhere else. Auto-scroll should never be the default. |
| Follow only while they’re following. | If they’re at the live edge, keep the stream in view. If they scroll away, leave them there. |
| Every interaction is a signal. | Scrolling is not the only one. Selecting text, using the keyboard, opening a link, or searching should all stop the interface from moving. |
| Start a new turn near the top of the viewport. | This gives the new turn somewhere it can be read from the beginning. |
| Then stream in the answer. | The answer should grow into the screen, not immediately push everything away. |
| Keep part of the previous conversation in context. | The prompt and reply should stay visually connected, and enough of the previous turn should remain visible so the reader knows where they are. |
| Let new content arrive offscreen. | The conversation can keep streaming without changing what the reader is looking at. |
| Show what’s happening out of view. | Make it clear when a response is still streaming or when new messages have arrived. |
| Make it easy to return to the latest reply. | A “Jump to latest” action should bring the reader back and resume following. |
| Let people jump anywhere in the conversation. | Long threads need message links, search, unread markers, and direct navigation. |
| Reopen where the reader left off. | A saved conversation should open at the last meaningful turn. Often this is the last user message. Not the absolute bottom. |
| Keep the reader’s place when layout changes. | Images load. Markdown expands. Code blocks render. Older messages appear above. None of that should make the reader lose their place. |
| Handle interruptions without stealing position. | Stopping, retrying, regenerating, branching, or errors should not unexpectedly move the conversation. |
| Stay responsive in long threads. | Streaming text, markdown, code, images, and long history should still feel responsive. |
| Be accessible without the noise. | Keep the transcript navigable, preserve keyboard focus, and announce important events at a comfortable pace. |

Never move the reader against their intent.

## MessageScroller

MessageScroller is a chat transcript scroller built for these behaviors. `MessageScrollerState` owns the scroll state and transcript-row behavior: opening position, streamed output, new-turn anchoring, prepended history, visibility, and scroll controls. `MessageScroller` is the styled frame that renders it.

MessageScroller is scoped to the scroll viewport. It does not own messages, AI state, transport, persistence, branching, or model state. Your product code stays focused on composing messages, markers, tools, attachments, and prompt inputs.

It gives you the scroll behavior that chat needs, without taking over the rest of the chat UI.

## Usage

```rust
use rustcn::{Message, MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem, MessageScrollerState};
```

```rust
let state = cx.new(|_| MessageScrollerState::new());

markup! {
    <MessageScroller state={&state}>
        <MessageScrollerContent>
            {..messages.iter().map(|message| markup! {
                <MessageScrollerItem
                    message_id={message.id}
                    scroll_anchor={message.role == Role::User}
                >
                    <Message />
                </MessageScrollerItem>
            })}
        </MessageScrollerContent>
        <MessageScrollerButton />
    </MessageScroller>
}
```

`MessageScroller` fills its parent, so place it inside a height-constrained container.

```rust
markup! {
    <div flex flex_col h_full>
        <MessageScroller flex_1 state={&state}>
            // transcript
        </MessageScroller>
    </div>
}
```

## Composition

```rust
let state = cx.new(|_| MessageScrollerState::new());

MessageScroller::new()
    .state(&state)
    .child(
        MessageScrollerContent::new()
            .child(MessageScrollerItem::new().child("a message, marker, or row"))
            .child(MessageScrollerItem::new())
            .child(MessageScrollerItem::new()),
    )
    .child(MessageScrollerButton::new())
```

| Part | Role |
| --- | --- |
| `MessageScrollerState` | The headless state. Owns the scroll state and the settings for opening position, auto-scroll, anchoring, scroll commands, and visibility tracking. |
| `MessageScroller` | The styled frame. Lays out the viewport, content, and controls, and scrolls. Preserves the visible row when older messages are prepended. |
| `MessageScrollerContent` | The transcript container. Holds the rows. |
| `MessageScrollerItem` | The transcript row boundary. Wrap every direct child of the content so the scroller can measure, anchor, preserve position, track visibility, and jump to it. An item can be a message, marker, typing indicator, separator, join/leave event, or "load earlier" row. |
| `MessageScrollerButton` | The scroll control. Scrolls to the end of the transcript and is hidden until there is content below. |

## Anchoring Turns

A turn is the part of the conversation that starts a new exchange. In a simple AI chat, that is usually the user's message and the assistant reply that follows.

An anchor is the row the viewport should treat as the start of that turn. Mark that row with `scroll_anchor`. When a new anchor is appended, the viewport moves it near the top and keeps a peek of the previous item above it, so the new turn does not feel detached from its context.

```rust
MessageScrollerItem::new()
    .message_id(message.id)
    .scroll_anchor(message.role == Role::User)
```

Scroll anchors are not tied to message role. You can turn any row into an anchor: a user message, a system marker, a handoff event, or anything else that starts a meaningful turn. `MessageScroller` only needs to know which row should anchor the viewport.

In the following example, the user's message is anchored. When you send a new message, the viewport anchors it near the top and appends the assistant reply below it. Toggle the anchor to the assistant's message to see the difference.

<ComponentPreview name="message_scroller_anchoring" compact padding="64 40" theme="blue" />

## Group Chat

In a group chat, the turn boundary is more specific than "the user message". It is often the message that asks the model to respond, or a marker like "Marcus joined the chat". Typing indicators and history controls usually should not anchor.

Because anchoring is role-independent, you can anchor a marker just as easily as a message.

```rust
MessageScrollerItem::new()
    .message_id("marcus-joined")
    .scroll_anchor(true)
    .child(
        Marker::new()
            .variant(MarkerVariant::Separator)
            .child("Marcus joined the chat"),
    )
```

<ComponentPreview name="message_scroller_group_chat" compact padding="64 40" theme="blue" />

## Keeping Context Visible

When a new turn starts, it should still feel like part of the same continuous thread. `scroll_previous_item_peek` keeps a slice of the previous item visible above the anchor, so the reader keeps their context instead of feeling like the conversation restarted on a blank page.

```rust
MessageScrollerState::new().scroll_previous_item_peek(px(64.))
```

Adjust the peek amount in the example below to see how it affects the conversation.

<ComponentPreview name="message_scroller_previous_context" compact padding="64 40" theme="blue" />

## Following the Live Edge

When the reader is at the live edge, either because they stayed there or returned there, `auto_scroll` keeps streamed replies in view as they grow. Scrolling away from the live edge releases the view, whether by wheel or trackpad. An explicit message jump releases it too. New chunks can then arrive without moving the reader.

`auto_scroll` composes with turn anchoring. When a new turn anchors near the top, the view stays put while the reply streams into the room below it. Once the reply fills the viewport, the reader is back at the live edge and follow-output takes over from the anchor.

```rust
MessageScrollerState::new().auto_scroll(true)
```

<ComponentPreview name="message_scroller_streaming" compact padding="64 40" theme="blue" />

Calling `scroll_to_end`, or pressing `MessageScrollerButton`, re-engages follow-output when `auto_scroll` is enabled, so a reader who scrolled away can return to the live edge and keep following.

## Opening Saved Threads

It can seem reasonable to reopen a saved thread at the absolute end of the transcript, but that often drops the reader into the conversation without enough context. A better default is `MessageScrollerPosition::LastAnchor`: show the last meaningful turn, like the user's latest message, with the reply below it.

That gives the reader an immediate place in the thread. They can see what they asked, where the answer starts, and continue from there without reconstructing the conversation from the bottom edge.

```rust
MessageScrollerState::new().default_scroll_position(MessageScrollerPosition::LastAnchor)
```

<ComponentPreview name="message_scroller_opening_position" compact padding="64 40" theme="blue" />

`MessageScrollerPosition::LastAnchor` is keyed on `scroll_anchor`, not message role. If no anchor exists, or the last anchored turn already fits in the viewport, it falls back to `MessageScrollerPosition::End`.

Use `MessageScrollerPosition::Start` when you want to resume at the beginning of a conversation, or `MessageScrollerPosition::End` when the absolute latest message is the right place to land.

## Loading Earlier Messages

Loading earlier messages should not move the conversation the reader is already looking at. When older rows are prepended above the current transcript, `MessageScroller` preserves the visible row so the reader stays in the same place while history loads above them.

This is enabled by default through `preserve_scroll_on_prepend`.

<ComponentPreview name="message_scroller_load_history" compact padding="64 40" theme="blue" />

Use stable `message_id` values for message rows. That gives the scroller a specific row to preserve instead of guessing from whichever pixel happens to sit at the viewport edge.

## Jumping to Messages

Search results, permalinks, outline items, and toolbar buttons often need to drive the transcript from outside the message list. Call the methods of the `MessageScrollerState` entity for those controls. They work from any view that holds the entity, including controls rendered outside the `MessageScroller` frame.

```rust
state.update(cx, |state, cx| state.scroll_to_message("command-compare", cx));
state.update(cx, |state, cx| state.scroll_to_end(cx));
state.update(cx, |state, cx| state.scroll_to_start(cx));
```

<ComponentPreview name="message_scroller_commands" compact padding="64 40" theme="blue" />

`scroll_to_message` targets the `message_id` of `MessageScrollerItem`, so rows that need to be addressable should have stable ids. `scroll_to_message` returns `false` when the target is not mounted and cannot be queued.

`scroll_to_message` can queue a target before items exist, which covers client-resolved permalinks while the transcript mounts. After rows have mounted, a missing id returns `false` instead of starting a guessed retry loop. A `true` result means the scroll ran or was queued, not that the row is already in view.

## Tracking the Reader's Position

Use `current_anchor_id` and `visible_message_ids` of `MessageScrollerState` to track the reader's position in the conversation. A common example is a table-of-contents or a jump menu that highlights the current anchored turn.

```rust
let current = state.read(cx).current_anchor_id();
let visible = state.read(cx).visible_message_ids();
```

<ComponentPreview name="message_scroller_visibility" compact padding="64 40" theme="blue" />

`current_anchor_id` answers "where am I" by reporting the current anchored turn, and it stays set after that anchor scrolls above the viewport. `visible_message_ids` answers "what is on screen", in document order.

Rows need a `message_id` to participate.

## Reading Scroll State

Use `scrollable` of `MessageScrollerState` when you need the scroll state, such as a status indicator or a custom jump to latest control. It reports which edges the viewport can still scroll toward; at the start or end is the negation (`!start` / `!end`), and scrollable at all is `start || end`.

```rust
let MessageScrollerScrollable { start, end } = state.read(cx).scrollable();
```

<ComponentPreview name="message_scroller_scrollable" compact padding="64 40" theme="blue" />

## API Reference

`MessageScroller`, `MessageScrollerContent` and `MessageScrollerItem` also take the `Styled` attributes, such as `p_4` and `gap_4`.

`MessageScrollerState`, created with `cx.new(|_| MessageScrollerState::new())`:

| Attribute | Type | Default |
| --- | --- | --- |
| `auto_scroll` | `bool` | `false` |
| `default_scroll_position` | `MessageScrollerPosition::Start \| End \| LastAnchor` | `End` |
| `scroll_margin` | `Pixels` | `px(0.)` |
| `scroll_previous_item_peek` | `Pixels` | `px(64.)` |
| `preserve_scroll_on_prepend` | `bool` | `true` |

`MessageScroller`:

| Attribute | Type | Default |
| --- | --- | --- |
| `state` | `&Entity<MessageScrollerState>` | a state with the defaults |
| `id` | `impl Into<ElementId>` | the call site |
| `child` | `MessageScrollerContent \| MessageScrollerButton` | - |

`MessageScrollerContent`:

| Attribute | Type | Default |
| --- | --- | --- |
| `child` | `MessageScrollerItem` | - |

`MessageScrollerItem`:

| Attribute | Type | Default |
| --- | --- | --- |
| `message_id` | `impl Into<SharedString>` | - |
| `scroll_anchor` | `bool` | `false` |
| `child` | `impl IntoElement` | - |

`MessageScrollerButton`:

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | the call site |

The methods of `MessageScrollerState`:

| Method | Returns | Description |
| --- | --- | --- |
| `scroll_to_message(id, cx)` | `bool` | Puts the row with `message_id` `scroll_margin` below the top. Queued before the first layout; `false` for an unknown id. |
| `scroll_to_start(cx)` | `bool` | Scrolls to the first row. `false` before the first layout. |
| `scroll_to_end(cx)` | `bool` | Scrolls to the bottom and follows again with `auto_scroll`. `false` before the first layout. |
| `scrollable()` | `MessageScrollerScrollable` | The edges the viewport can still scroll toward: `start` and `end`. |
| `current_anchor_id()` | `Option<SharedString>` | The id of the current anchored turn. |
| `visible_message_ids()` | `Vec<SharedString>` | The ids of the rows in the viewport, in order. |
| `set_scroll_previous_item_peek(peek, cx)` | `()` | Changes the peek for the next anchored turns. |
