---
title: Trace
description: The building block for reasoning, tool calls, sources and more.
---

<ComponentPreview name="trace_demo" compact />

`Trace` is a list of lines. Each line has an icon, a title, and an optional description and status. A line can expand to show more detail, link to a page, or open a dialog or sheet.

Every line has the same shape, so reasoning, tool calls, sources and plans built from `Trace` look and behave the same.

Use `Trace` for the steps an agent takes, like calling a tool, running a subagent or editing a file. Use `Message` for its reply, and `Marker` for notes and dividers between turns.

## Built with Trace

Every pattern below is a composition of `Trace` parts.

| Pattern | Shows |
| --- | --- |
| Chain of Thought | A summary that expands into the steps behind it. |
| Plan | The steps the agent plans to take, and how far it has got. |
| Queue | The agent's todo list, split into what is left and what is done. |
| Reasoning | The agent's thinking as it streams. |
| Sources | The links the agent used for a reply. |
| Stack Trace | A failed tool call and its stack frames. |
| Subagent | A subagent run, with its tool calls and result. |
| Task | The steps the agent takes, as it takes them. |
| Terminal | A command the agent runs, with its output as it streams. |
| Test Results | A test run by the agent, with its suites and failures. |
| Tool | A tool call the agent makes, from input to output. |

## Usage

Use a `TraceLine` for a single step:

```rust
use rustcn::{Icon, IconName, Trace, TraceIcon, TraceLine, TraceTitle};
```

```rust
markup! {
    <Trace>
        <TraceLine>
            <TraceIcon>{Icon::new(IconName::Search)}</TraceIcon>
            <TraceTitle>"Searched for minimumReleaseAge"</TraceTitle>
        </TraceLine>
    </Trace>
}
```

Wrap the line in a `TraceCollapsible` to show more detail when it expands:

```rust
use rustcn::{
    Icon, IconName, Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger,
    TraceIcon, TraceLine, TraceTitle,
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
                    <TraceTitle>"Ran node --version"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>"v24.18.0"</TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Composition

Use the following composition to build a trace line:

```rust
Trace::new().child(
    TraceLine::new()
        .child(TraceIcon::new().child(Icon::new(IconName::FileText)))
        .child(TraceTitle::new().child("Read apps/v4/lib/docs.ts"))
        .child(TraceDescription::new().child("12 lines"))
        .child(TraceIcon::new().child(Icon::new(IconName::ChevronRight))),
)
```

Wrap the line in a `TraceCollapsible` to show more detail when it expands:

```rust
Trace::new().child(
    TraceCollapsible::new()
        .open(open)
        .on_open_change(|open, window, cx| { /* store open */ })
        .child(TraceCollapsibleTrigger::new().child(TraceLine::new().child(...)))
        .child(TraceCollapsibleContent::new().child(...)),
)
```

`TraceLine` is always the line. To make a line do something, give it `on_click` or put it in a `TraceCollapsibleTrigger`. `TraceCollapsible` passes `open` to its trigger and its content.

## Features

One row for reasoning, tool calls, sources, plans and tasks. Rows expand, or open a link, a dialog or a sheet on click. Lines have the `Running`, `Error` and `Pending` statuses. Rows nest, so a summary expands into steps and a step into its output. Every part takes the `Styled` attributes.

## Trace Line

Use a `TraceLine` on its own for a step with no detail to show. It reads as plain text.

<ComponentPreview name="trace_static" compact />

## Status

Set `status` on `TraceLine` when a step is running, has failed or hasn't started yet.

<ComponentPreview name="trace_status" compact />

| Status | Use for |
| --- | --- |
| `TraceStatus::Done` (the default) | Work that is done: "Ran pnpm install". |
| `TraceStatus::Error` | Work that failed. Say so in the title: "Failed to run pnpm lint". |
| `TraceStatus::Running` | Work in progress. Write the title in the present tense: "Running pnpm build". |
| `TraceStatus::Pending` | Work that has not started, such as a plan step: "Run pnpm test". |

## Description

Put secondary text such as a diff stat, a duration or a count in a `TraceDescription` after the `TraceTitle`. It does not truncate.

<ComponentPreview name="trace_description" compact />

## Collapsible

Wrap the line in a `TraceCollapsible` to show more detail when it expands. Put the `TraceLine` inside `TraceCollapsibleTrigger` and the detail in `TraceCollapsibleContent`.

<ComponentPreview name="trace_collapsible" compact />

## Open State

Rows start closed. Keep `open` in your view: start it at `true` to start open, and update it in `on_open_change`.

<ComponentPreview name="trace_open" compact />

To open a row while it streams and let the reader's click win, keep an `Option<bool>` and pass `open.unwrap_or(running)`.

```rust
struct Reasoning {
    open: Option<bool>,
}

markup! {
    <TraceCollapsible
        open={self.open.unwrap_or(running)}
        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
            this.open = Some(open);
            cx.notify();
        })}
    >
        <TraceCollapsibleTrigger>
            <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                ...
            </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent>{text}</TraceCollapsibleContent>
    </TraceCollapsible>
}
```

## Link

Give the `TraceLine` an `on_click` that opens the page. For a page in the browser, use an arrow-up-right icon.

<ComponentPreview name="trace_link" compact />

```rust
markup! {
    <TraceLine on_click={|_, _, cx| cx.open_url("https://docs.astro.build")}>
        <TraceTitle>"Install Astro"</TraceTitle>
        <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
    </TraceLine>
}
```

## Dialog

Give the `TraceLine` an `on_click` that opens the dialog. The dialog owns Escape and closing.

<ComponentPreview name="trace_dialog" compact />

```rust
markup! {
    <TraceLine
        on_click={cx.listener(|this, _, _, cx| {
            this.open = true;
            cx.notify();
        })}
    >
        <TraceTitle>"Searched the web for cache keys"</TraceTitle>
        <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
    </TraceLine>
    <Dialog open={self.open} on_close={...}>...</Dialog>
}
```

## Sheet

The same shape as the dialog. `Drawer` works the same way.

<ComponentPreview name="trace_sheet" compact />

## Group

Put rows that sit next to each other in a `Trace`. Each row keeps its own width.

<ComponentPreview name="trace_group" compact />

## Sources

A collapsible row whose detail is a `Trace` of link rows.

<ComponentPreview name="trace_sources" compact />

## Chain of Thought

A chain of thought is a collapsible row with step rows inside. Set the parent's status and title from its children.

<ComponentPreview name="trace_steps" compact />

## Commit

A commit is a collapsible row with a line for each changed file. Say what changed in the title, Added, Edited or Deleted, and put the line counts in the description. Each file opens its diff in a sheet.

<ComponentPreview name="trace_commit" compact />

## Whole Turn

Three levels: the turn, a summary, and the rows. Text between steps sits between two `Trace` lists.

<ComponentPreview name="trace_turn" compact />

## Reasoning

Show the reasoning of a reply. The row is a `TraceLine` until the first text arrives. See Open State.

<ComponentPreview name="trace_thinking" compact />

## Tool

Show the tool calls of a reply, from running to done or failed.

<ComponentPreview name="trace_tool_calls" compact />

## API Reference

Every part also takes the `Styled` attributes.

| Attribute | Type | Default |
| --- | --- | --- |
| `TraceLine::id` | `impl Into<ElementId>` | call site |
| `TraceLine::status` | `TraceStatus::Done \| Running \| Error \| Pending` | `Done` |
| `TraceLine::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `TraceLine::child` | `TraceIcon \| TraceTitle \| TraceDescription` | - |
| `TraceIcon::child` | `impl IntoElement` | - |
| `TraceTitle::child` | `impl IntoElement` | - |
| `TraceDescription::child` | `impl IntoElement` | - |
| `TraceCollapsibleContent::child` | `impl IntoElement` | - |
| `Trace::child` | `impl IntoElement` | - |
| `TraceCollapsible::open` | `bool` | `false` |
| `TraceCollapsible::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `TraceCollapsible::child` | `TraceCollapsibleTrigger \| TraceCollapsibleContent` | - |
| `TraceCollapsibleTrigger::id` | `impl Into<ElementId>` | call site |
| `TraceCollapsibleTrigger::child` | `TraceLine` | - |
