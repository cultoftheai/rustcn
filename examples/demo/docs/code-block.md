---
title: Code Block
description: Displays code, terminal output and diffs with an optional header, line numbers and a copy button.
---

<ComponentPreview name="code_block_demo" compact />

`CodeBlock` displays code, terminal output, logs and diffs. It has a header with a title and actions, line numbers, wrapping, diff and highlighted lines, and a small size for tool output.

## Usage

```rust
use rustcn::{
    CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockFooter,
    CodeBlockHeader, CodeBlockLine, CodeBlockTitle,
};
```

```rust
markup! {
    <CodeBlock>
        <CodeBlockHeader>
            <CodeBlockTitle>"Terminal"</CodeBlockTitle>
            <CodeBlockActions>
                <CodeBlockCopyButton value={output} />
            </CodeBlockActions>
        </CodeBlockHeader>
        <CodeBlockContent>{output}</CodeBlockContent>
    </CodeBlock>
}
```

## Composition

A `CodeBlock` holds a `CodeBlockHeader`, a `CodeBlockContent` and a `CodeBlockFooter`. The header holds a `CodeBlockTitle` and `CodeBlockActions` with buttons such as `CodeBlockCopyButton`. Without a header, put `CodeBlockActions` directly in the `CodeBlock` to float them.

`CodeBlockContent` takes a string or a list of `CodeBlockLine`. Use lines when you need line variants.

```rust
CodeBlock::new()
    .child(
        CodeBlockHeader::new()
            .child(CodeBlockTitle::new().child("Terminal"))
            .child(CodeBlockActions::new().child(CodeBlockCopyButton::new().value(output))),
    )
    .child(CodeBlockContent::new().child(output))
    .child(CodeBlockFooter::new())
```

## Basic

Pass a string to `CodeBlockContent`. It is split into lines.

<ComponentPreview name="code_block_basic" compact />

## Header

`CodeBlockHeader` holds a `CodeBlockTitle` and `CodeBlockActions`. `CodeBlockCopyButton` copies its `value`.

<ComponentPreview name="code_block_header" compact />

A long title truncates.

## Actions

`CodeBlockActions` holds any number of buttons. For a wrap toggle, keep the state in your view and pass it to `wrap`.

<ComponentPreview name="code_block_actions" compact />

```rust
markup! {
    <CodeBlockActions>
        <Button
            variant={ButtonVariant::Ghost}
            size={ButtonSize::IconExtraSmall}
            on_click={cx.listener(|this, _, _, cx| {
                this.wrap = !this.wrap;
                cx.notify();
            })}
        >
            {Icon::new(IconName::WrapText).size_3()}
        </Button>
        <CodeBlockCopyButton value={OUTPUT} />
    </CodeBlockActions>
    <CodeBlockContent wrap={self.wrap}>{OUTPUT}</CodeBlockContent>
}
```

## Floating Actions

Without a header, put `CodeBlockActions` directly inside `CodeBlock`. The actions float at the top right and stay hidden until the pointer is over the block.

<ComponentPreview name="code_block_floating_actions" compact />

## Line Numbers

Add `line_numbers` to `CodeBlockContent`. A string child is split into lines.

<ComponentPreview name="code_block_line_numbers" compact />

## Start Line

Set `start_line` to number lines from a given line, for a snippet from the middle of a file. The gutter grows to fit the widest number.

<ComponentPreview name="code_block_start_line" compact />

## Wrap

Long lines scroll by default. Add `wrap` to wrap them, which suits tool output and error messages. To let the reader toggle it, see Actions.

<ComponentPreview name="code_block_wrap" compact />

## Highlighted Lines

Render each line as a `CodeBlockLine` and set `variant={CodeBlockLineVariant::Highlighted}` on the lines to call out.

<ComponentPreview name="code_block_highlighted_lines" compact />

## Diff

Set `variant={CodeBlockLineVariant::Added}` or `variant={CodeBlockLineVariant::Removed}` on a `CodeBlockLine`. Each one adds a `+` or `−` marker.

<ComponentPreview name="code_block_diff" compact />

## Height

Cap the height with `max_h` on `CodeBlockContent`. The content scrolls inside the block.

<ComponentPreview name="code_block_height" compact />

## Show More

`CodeBlockFooter` is a slot below the content. For Show More, cap the content while it is collapsed and put a ghost `ExtraSmall` `Button` in the footer.

<ComponentPreview name="code_block_show_more" compact />

```rust
let content = CodeBlockContent::new().line_numbers(true).child(CODE);
let content = if self.expanded {
    content
} else {
    content.max_h(px(256.)).overflow_y_hidden()
};

markup! {
    {content}
    <CodeBlockFooter justify_center>
        <Button
            variant={ButtonVariant::Ghost}
            size={ButtonSize::ExtraSmall}
            on_click={cx.listener(|this, _, _, cx| {
                this.expanded = !this.expanded;
                cx.notify();
            })}
        >
            {if self.expanded { "Show less" } else { "Show more" }}
        </Button>
    </CodeBlockFooter>
}
```

To keep a long block from taking over the page, raise the cap instead of removing it. The expanded content scrolls.

<ComponentPreview name="code_block_show_more_scroll" compact />

## Size

Use `size={CodeBlockSize::Small}` for tool output. It has tighter padding and `text_xs` text.

<ComponentPreview name="code_block_size" compact />

## Destructive

Use `variant={CodeBlockVariant::Destructive}` for errors and failed output.

<ComponentPreview name="code_block_destructive" compact />

## Trace

Put a `CodeBlock` with `size={CodeBlockSize::Small}` in `TraceCollapsibleContent` for tool and terminal output. Add `wrap=true` and `max_h={px(256.)}` to `CodeBlockContent` so long output wraps and scrolls inside the trace. The block sets its own text color, so `TraceCollapsibleContent` does not mute it.

<ComponentPreview name="code_block_trace" compact />

## Tabs

Show several files with Tabs, one `CodeBlock` in each `TabsContent`.

<ComponentPreview name="code_block_tabs" compact />

## Message

Put a `CodeBlock` between paragraphs inside a `Message`.

<ComponentPreview name="code_block_chat" compact />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `CodeBlock::variant` | `CodeBlockVariant::Default \| Destructive` | `Default` |
| `CodeBlock::size` | `CodeBlockSize::Default \| Small` | `Default` |
| `CodeBlock::child` | `CodeBlockHeader \| CodeBlockActions \| CodeBlockContent \| CodeBlockFooter` | - |
| `CodeBlockHeader::child` | `CodeBlockTitle \| CodeBlockActions` | - |
| `CodeBlockTitle::icon` | `IconName` | - |
| `CodeBlockTitle::child` | `impl IntoElement` | - |
| `CodeBlockActions::child` | `impl IntoElement` | - |
| `CodeBlockCopyButton::value` | `impl Into<SharedString>` | empty |
| `CodeBlockCopyButton::id` | `impl Into<ElementId>` | call site |
| `CodeBlockContent::id` | `impl Into<ElementId>` | call site |
| `CodeBlockContent::wrap` | `bool` | `false` |
| `CodeBlockContent::line_numbers` | `bool` | `false` |
| `CodeBlockContent::start_line` | `usize` | `1` |
| `CodeBlockContent::child` | `impl Into<SharedString> \| CodeBlockLine` | - |
| `CodeBlockLine::variant` | `CodeBlockLineVariant::Default \| Added \| Removed \| Highlighted` | `Default` |
| `CodeBlockLine::child` | `impl IntoElement` | - |
| `CodeBlockFooter::child` | `impl IntoElement` | - |
