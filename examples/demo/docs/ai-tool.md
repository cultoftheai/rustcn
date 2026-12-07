---
title: Tool
description: Displays a tool call the agent makes, from input to output.
group: ai-elements
---

<ComponentPreview name="tool_demo" compact />

Tool is a tool call the agent makes, such as running a command or reading a file. The line follows the call from input to output, including errors and calls that wait for approval.

Tool is built with `Trace` with a `TraceCollapsible` for each call that has output.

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
                    <TraceTitle>"Ran git status --short"</TraceTitle>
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

## States

Trace does not read tool calls. Map the state of each call to a `status` and a title.

<ComponentPreview name="tool_states" compact />

| Tool call state | `status` | Title |
|---|---|---|
| `input-streaming`, `input-available` | `TraceStatus::Running` while the chat streams | Running … |
| `input-streaming`, `input-available` after the chat stops | `TraceStatus::Error` | Failed to run … |
| `approval-requested` | - | Not a line. An `Item` outside `Trace` with Approve and Deny buttons. |
| `approval-responded` | `TraceStatus::Running` if approved, `TraceStatus::Done` if not | Running … if approved, Denied … if not |
| `output-available` | `TraceStatus::Done` | Ran … |
| `output-error` | `TraceStatus::Error` | Failed to run … |
| `output-denied` | `TraceStatus::Done` | Denied … |

A tool is a plain `TraceLine` while it runs, and a `TraceCollapsible` once its output arrives.

```rust
enum ToolState {
    Input,
    Done(&'static str),
    Failed(&'static str),
    Denied,
}

fn tool_line(&self, ix: usize, command: &str, state: &ToolState, cx: &mut Context<Self>) -> AnyElement {
    let output = match state {
        ToolState::Denied => {
            return markup! {
                <TraceLine id={("tool-line", ix)}>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>{format!("Denied {command}")}</TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
        ToolState::Done(output) | ToolState::Failed(output) => *output,
        ToolState::Input => {
            return markup! {
                <TraceLine
                    id={("tool-line", ix)}
                    status={if self.streaming { TraceStatus::Running } else { TraceStatus::Error }}
                >
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>
                        {format!("{} {command}", if self.streaming { "Running" } else { "Failed to run" })}
                    </TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
    };
    let failed = matches!(state, ToolState::Failed(_));
    let view = cx.entity();
    markup! {
        <TraceCollapsible
            open={self.open[ix]}
            on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                this.open[ix] = open;
                cx.notify();
            })}
        >
            <TraceCollapsibleTrigger id={("tool", ix)}>
                <TraceLine status={if failed { TraceStatus::Error } else { TraceStatus::Done }}>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>
                        {format!("{} {command}", if failed { "Failed to run" } else { "Ran" })}
                    </TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <CodeBlock size={CodeBlockSize::Small}>
                    <CodeBlockContent wrap=true max_h={px(256.)}>{output}</CodeBlockContent>
                </CodeBlock>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    }
    .into_any_element()
}
```

```rust
markup! {
    <Trace>
        for (ix, (command, state)) in self.tools.iter().enumerate() {
            {self.tool_line(ix, command, state, cx)}
        }
    </Trace>
}
```

## Output in a Sheet

For long output, give the `TraceLine` an `on_click` that opens a `Sheet`, and show the output in the sheet.

<ComponentPreview name="tool_sheet" compact />

See the Sheet section of the Trace page.

## Approval

A pending approval is a question for the person, not a step the agent took, so it sits outside `Trace` as an `Item`. Once the person answers, the tool goes back to being a line. See Confirmation.

<ComponentPreview name="tool_approval" compact />

```rust
markup! {
    <Item variant={ItemVariant::Outline} size={ItemSize::Small}>
        <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Terminal)}</ItemMedia>
        <ItemContent>
            <ItemTitle>{format!("Run {command}?")}</ItemTitle>
        </ItemContent>
        <ItemActions>
            <Button
                size={ButtonSize::Small}
                variant={ButtonVariant::Outline}
                on_click={cx.listener(|this, _, _, cx| this.answer(false, cx))}
            >
                "Deny"
            </Button>
            <Button
                size={ButtonSize::Small}
                on_click={cx.listener(|this, _, _, cx| this.answer(true, cx))}
            >
                "Approve"
            </Button>
        </ItemActions>
    </Item>
}
```

## API Reference

Tool has no API of its own. See the API reference of `Trace` and `Code Block`.
