---
title: Task
description: Displays the steps the agent takes, as it takes them.
group: ai-elements
---

<ComponentPreview name="task_demo" compact />

Task is a piece of work the agent is doing, such as finding the project files or updating a page. Each step, like a search, a read or an edit, appears under the task when the agent takes it.

Task is built with `Trace` with a `TraceCollapsible` for each task.

## Task or Plan

Both are a list of steps under a collapsible line. The difference is when the steps are known.

Use Plan when the agent decides the steps before it starts. Use Task when the steps come from the work itself, and the agent only knows the next one once it has taken the last.

|  | Plan | Task |
| --- | --- | --- |
| Steps | Every step, from the start | Each step, once the agent takes it |
| Pending steps | Yes, waiting their turn | None |
| Title | The goal, with progress: "2 of 4 done" | What the agent is doing, then what it did |
| Per reply | One plan | One or more tasks, each closing when it is done |

## Usage

Start `open` at `true` in your view to show the steps from the start.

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
                    <TraceTitle>"Found the project files"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::Search)}</TraceIcon>
                        <TraceTitle>"Searched for app/page.tsx"</TraceTitle>
                    </TraceLine>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                        <TraceTitle>"Read app/page.tsx"</TraceTitle>
                    </TraceLine>
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Status

Set the task's status from its steps. Write the title in the present tense while the task runs, and in the past tense once it is done.

| Steps | `status` | Title |
| --- | --- | --- |
| A step is still running | `TraceStatus::Running` | Updating the page metadata |
| A step failed | `TraceStatus::Error` | Failed to update the page metadata |
| Every step is done | `TraceStatus::Done` (the default) | Updated the page metadata |

Put several tasks in one `Trace`. Keep the running task open, and close each task once it is done.

## API Reference

Task is built with `Trace`. See the API Reference of the Trace page.
