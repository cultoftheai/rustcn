---
title: Queue
description: Displays the agent's todo list, split into what is left and what is done.
group: ai-elements
---

<ComponentPreview name="queue_demo" compact />

Queue is the agent's todo list. Todos sit in two sections, To do and Completed, and the icon on each todo shows its status. The agent updates the list as it works, so a todo moves from one section to the other when it is done.

Queue is built with `Trace` with a `TraceCollapsible` for each section.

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
            open={self.to_do_open}
            on_open_change={move |open, _, cx| to_do.update(cx, |this, cx| {
                this.to_do_open = open;
                cx.notify();
            })}
        >
            <TraceCollapsibleTrigger>
                <TraceLine>
                    <TraceIcon>{Icon::new(IconName::ListTodo)}</TraceIcon>
                    <TraceTitle>"2 to do"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::Circle)}</TraceIcon>
                        <TraceTitle>"Update the registry snapshots"</TraceTitle>
                    </TraceLine>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::Circle)}</TraceIcon>
                        <TraceTitle>"Add tests for the combobox"</TraceTitle>
                    </TraceLine>
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
        <TraceCollapsible
            open={self.completed_open}
            on_open_change={move |open, _, cx| completed.update(cx, |this, cx| {
                this.completed_open = open;
                cx.notify();
            })}
        >
            <TraceCollapsibleTrigger>
                <TraceLine>
                    <TraceIcon>{Icon::new(IconName::ListChecks)}</TraceIcon>
                    <TraceTitle>"1 completed"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>"Add a changeset"</TraceTitle>
                    </TraceLine>
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

Keep `open` of each section in your view. Start it at `true` to start the section open.

## Descriptions

A todo with a description is a `TraceCollapsible` that opens to show it. A todo without one stays a `TraceLine`.

<ComponentPreview name="queue_descriptions" compact />

```rust
markup! {
    <TraceCollapsible
        open={self.open}
        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
            this.open = open;
            cx.notify();
        })}
    >
        <TraceCollapsibleTrigger>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::Circle)}</TraceIcon>
                <TraceTitle>"Fix the focus ring on the select trigger"</TraceTitle>
            </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent>"It is clipped by overflow-hidden on the field."</TraceCollapsibleContent>
    </TraceCollapsible>
}
```

## API Reference

Queue has no API of its own. It is built with `Trace`: see the API reference of the Trace page.
