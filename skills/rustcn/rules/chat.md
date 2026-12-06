# Chat and Messaging

Compose conversations from the chat components. Don't hand-roll bubbles, scroll containers,
dividers or attachment cards.

## Contents

- Threads use MessageScroller
- Rows use Message
- Surfaces use Bubble
- Attachments use Attachment
- Notes and dividers use Marker
- Assistant activity uses Trace
- Code and tool output use CodeBlock
- The prompt is an InputGroup
- Chat screen layout

---

## Threads use MessageScroller

A conversation that scrolls, follows streamed text and jumps to the latest message is a
`MessageScroller`. Don't use `ScrollArea` or `overflow_y_scroll` with manual scroll code.

`MessageScroller` keeps its position in a `MessageScrollerState` entity. Create it once in `new`.
Every row is a `MessageScrollerItem` with a stable `message_id`. The person's turn is the
`scroll_anchor`, so a new turn settles near the top with the reply below it.
`MessageScrollerButton` goes inside `MessageScroller`, after the content.

**Incorrect:**

```rust
<div id="thread" flex_1 overflow_y_scroll>
    <div flex flex_col gap_6 p_4>
        for message in &self.messages { {message_row(message)} }
    </div>
</div>
```

**Correct:**

```rust
// In new: scroller: cx.new(|_| MessageScrollerState::new().auto_scroll(true)),
let rows = self.messages.iter().map(|message| {
    MessageScrollerItem::new()
        .message_id(message.id.clone())
        .scroll_anchor(message.role == Role::User)
        .child(message_view(message))
});
markup! {
    <MessageScroller state={&self.scroller}>
        <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
        <MessageScrollerButton />
    </MessageScroller>
}
```

`MessageScrollerState` also jumps (`scroll_to_message`, `scroll_to_end`), reports
`visible_message_ids`, and keeps the position when older messages are prepended
(`preserve_scroll_on_prepend`). Replace the entity to reset a conversation.

---

## Rows use Message

`Message` lays out one row: avatar, header, content, footer, aligned to a side.
`align={MessageAlign::End}` is the current user; the default start side is everyone else.
Group consecutive rows of one sender with `MessageGroup`.

```rust
<Message
    avatar=<Avatar image="images/sender.png" fallback="SR" />
    header="Sarah"
    footer="9:41 AM"
>
    <Bubble variant={BubbleVariant::Muted}>
        <BubbleContent>"The build failed during dependency installation."</BubbleContent>
    </Bubble>
</Message>
```

An assistant answer is a `Message` whose child is a column (`flex flex_col gap_3 w_full min_w_0`)
with a `Trace` and the reply text, without a bubble.

---

## Surfaces use Bubble

The message surface is `Bubble` + `BubbleContent`, never a `div` with `bg={theme.primary}` and
rounded corners. `align` matches the `Message` side.

- `BubbleVariant`: `Default`, `Secondary`, `Muted`, `Tinted`, `Outline`, `Ghost`,
  `Destructive`.
- `BubbleGroup` stacks several bubbles of one turn.
- `BubbleReactions` (with `side` and `align`) holds reaction `Badge`s. Don't position badges
  with `absolute`.

**Incorrect:**

```rust
<div rounded={theme.radius_2xl} bg={theme.primary} text_color={theme.primary_foreground} px_3 py_2>
    {text}
</div>
```

**Correct:**

```rust
<Message align={MessageAlign::End}>
    <Bubble align={BubbleAlign::End}>
        <BubbleContent>{text}</BubbleContent>
    </Bubble>
</Message>
```

---

## Attachments use Attachment

Files and images use `Attachment`, not `Item` or a custom card. Wire `state` to the real upload
status instead of adding a separate spinner.

- `state`: `AttachmentState::Idle`, `Uploading`, `Processing`, `Error`, `Done`.
- `media`: `AttachmentMedia::Icon(IconName::FileText)`, `AttachmentMedia::Image(path)`,
  `AttachmentMedia::Spinner`.
- `size` and `orientation` (`AttachmentOrientation::Vertical` for image tiles).
- `AttachmentGroup` lays several out in a scrolling row. Give each an `id={("file", ix)}`.

```rust
<Attachment
    media={AttachmentMedia::Icon(IconName::FileText)}
    title="homepage-feedback.pdf"
    description="PDF · 2.4 MB"
>
    <AttachmentAction icon={IconName::Download} />
</Attachment>
```

---

## Notes and dividers use Marker

Status lines ("Sarah joined"), date dividers ("Today") and labeled separators are `Marker`,
not a `Separator` with a centered label.

```rust
<Marker variant={MarkerVariant::Separator}>"Today"</Marker>
<Marker icon={Icon::new(IconName::GitBranch)}>"Switched to a new branch"</Marker>
<Marker icon=<Spinner />>"Thinking..."</Marker>
```

A checkpoint the reader can return to is a `Marker` separator after that message with a
`Button` that restores the conversation to it.

---

## Assistant activity uses Trace

What the assistant did or is doing (reasoning, tool calls, file reads, sources, plan steps) is a
`TraceLine` in a `Trace`. Not a hand-rolled `Collapsible`, not a `Marker`.

- A `TraceLine` holds a `TraceIcon` and a `TraceTitle`, then an optional `TraceDescription` for
  a count, a duration or a diff stat.
- `status` goes on the line: `TraceStatus::Running`, `Error`, `Pending` (a plan step not
  started), or `Done` (default). The words agree: "Running", "Ran", "Failed to run". Never dim a
  line with `opacity`.
- Behavior wraps the line:
  - nothing to open: the `TraceLine` alone;
  - expands: `TraceCollapsible` > `TraceCollapsibleTrigger` > `TraceLine`, then
    `TraceCollapsibleContent`. The view owns `open` with `on_open_change`;
  - link: `on_click` on the `TraceLine` with a trailing `TraceIcon` of
    `IconName::ArrowUpRight`;
  - overlay: a `Sheet` or `Dialog` opened from the line's `on_click`.
- A tool row is a plain `TraceLine` (status Running, a `Spinner` in its `TraceIcon`) until its
  output arrives, then a `TraceCollapsible` with the output in a `CodeBlock`.
- One `Trace` per run of steps. A text part ends the run.
- A pending approval is not a line. Render it outside the `Trace` as an `Item` with Approve
  and Deny in `ItemActions`.
- Give every line and trigger in a loop its own id.

```rust
<Trace>
    <TraceLine id={("step", ix)} status={TraceStatus::Running}>
        <TraceIcon><Spinner id={("step-spinner", ix)} /></TraceIcon>
        <TraceTitle>"Running pnpm build"</TraceTitle>
    </TraceLine>
    <TraceCollapsible
        open={self.output_open}
        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
            this.output_open = open;
            cx.notify();
        })}
    >
        <TraceCollapsibleTrigger>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                <TraceTitle>"Ran rg -l ThemeProvider app"</TraceTitle>
            </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent>
            <CodeBlock size={CodeBlockSize::Small}>
                <CodeBlockContent wrap=true max_h={px(256.)}>"app/layout.tsx"</CodeBlockContent>
            </CodeBlock>
        </TraceCollapsibleContent>
    </TraceCollapsible>
</Trace>
```

---

## Code and tool output use CodeBlock

Code in a reply and tool output use `CodeBlock`: a `CodeBlockHeader` with `CodeBlockTitle` and
`CodeBlockActions` (`CodeBlockCopyButton value={code}`), then `CodeBlockContent` with one
`CodeBlockLine` per line. `line_numbers=true`, `wrap=true`, `max_h` and
`CodeBlockVariant::Destructive` (failed output) are setters. Don't draw a monospace box by hand.

---

## The prompt is an InputGroup

The message composer is an `InputGroup` with an `InputGroupTextarea` and a toolbar in an
`InputGroupAddon align={InputGroupAddonAlign::BlockEnd}`: an attach menu, then the send
`InputGroupButton` pushed right with `ml_auto`. `submit_on_enter=true` sends on Enter; subscribe
to `TextareaEvent::Submit` in `new`.

```rust
<InputGroup>
    <InputGroupTextarea state={&self.prompt} placeholder="Ask anything..." submit_on_enter=true min_h={px(56.)} />
    <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
        <InputGroupButton variant={ButtonVariant::Outline} size={InputGroupButtonSize::IconSmall}>
            {Icon::new(IconName::Plus)}
        </InputGroupButton>
        <InputGroupButton
            variant={ButtonVariant::Primary}
            size={InputGroupButtonSize::IconSmall}
            ml_auto
            disabled={!self.can_send(cx)}
            on_click={cx.listener(|this, _, _, cx| this.send(cx))}
        >
            {Icon::new(IconName::ArrowUp)}
        </InputGroupButton>
    </InputGroupAddon>
</InputGroup>
```

Suggestions above the prompt are `Button`s (`ButtonVariant::Outline`, `ButtonSize::Small`) that
send their label.

---

## Chat screen layout

A chat screen is a full-height column: a header (`flex_none`), the thread (`flex_1 min_h_0`), the
prompt (`flex_none`). Show an `Empty` instead of the scroller while there are no messages.

```rust
<div flex flex_col size_full>
    {self.header(cx)}
    <div flex_1 min_h_0>
        if self.messages.is_empty() {
            <Empty h_full>...</Empty>
        } else {
            {self.thread()}
        }
    </div>
    <div flex_none p_4 pt_0>{self.prompt(cx)}</div>
</div>
```

In a sidebar app, this column is the content of the `SidebarInset`, with past conversations as
`SidebarMenuButton`s.
