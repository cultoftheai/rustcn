---
title: Terminal
description: Displays a command the agent runs, with its output as it streams.
group: ai-elements
---

<ComponentPreview name="terminal_demo" compact />

Terminal is a shell command the agent runs, such as a lint, a test run or a build. The line shows the command, and its output streams in underneath while it runs.

Terminal is built with `Trace` with a `TraceCollapsible` for each command.

## Usage

```rust
use rustcn::{
    CodeBlock, CodeBlockContent, CodeBlockSize, Icon, IconName, Trace, TraceCollapsible,
    TraceCollapsibleContent, TraceCollapsibleTrigger, TraceIcon, TraceLine, TraceTitle,
};
```

```rust
markup! {
    <Trace>
        <TraceCollapsible
            open={self.open}
            on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                this.open = open;
                cx.notify();
            })}
        >
            <TraceCollapsibleTrigger>
                <TraceLine>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>"Ran pnpm build"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <CodeBlock size={CodeBlockSize::Small}>
                    <CodeBlockContent wrap=true max_h={px(256.)}>{output}</CodeBlockContent>
                </CodeBlock>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Exit Code

A command that exits with any code other than `0` failed. Set `status={TraceStatus::Error}`.

<ComponentPreview name="terminal_error" compact />

| Command | `status` | Title |
| --- | --- | --- |
| Running | `TraceStatus::Running` | Running pnpm build |
| Exited with `0` | `TraceStatus::Done` (the default) | Ran pnpm build |
| Exited with another code | `TraceStatus::Error` | pnpm lint exited with code 1 |

The command is a tool call, so its states map the same way as in Tool.

## Open While Running

Open the line once the first output arrives, so the output is visible while the command runs. Leave it open or closed after that, as in the Open State section of Trace.

```rust
struct Terminal {
    open: Option<bool>,
}

markup! {
    <TraceCollapsible
        open={self.open.unwrap_or(running && !output.is_empty())}
        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
            this.open = Some(open);
            cx.notify();
        })}
    >
        ...
    </TraceCollapsible>
}
```

## API Reference

Terminal has no attributes of its own. See the API Reference of Trace.
