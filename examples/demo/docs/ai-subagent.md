---
title: Subagent
description: Displays a subagent run, with its tool calls and result.
group: ai-elements
---

<ComponentPreview name="subagent_demo" compact />

Subagent is a line for work the agent hands to a subagent. The run is the title, like "Ran the research agent". Open it for the tool calls the subagent made and what it found.

Subagent is built with `Trace` with a `TraceCollapsible` for the run and a nested `Trace` for its tool calls.

## Usage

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
                    <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                    <TraceTitle>"Ran the research agent"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent flex flex_col gap_3>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>"Ran grep -rn cacheKey scripts"</TraceTitle>
                    </TraceLine>
                </Trace>
                <div>"The cache is keyed on the commit SHA."</div>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Running

While the subagent runs, the line has `status={TraceStatus::Running}` and its content shows the tool calls so far. Add the result when the subagent finishes.

<ComponentPreview name="subagent_running" compact />

## Details

Put the task the subagent was given at the top of the content, with its model and tools as `Badge` items. Show how long it ran in a `TraceDescription` after the title.

<ComponentPreview name="subagent_details" compact />

## API Reference

Subagent is built with `Trace`. See the API Reference of the Trace page.
