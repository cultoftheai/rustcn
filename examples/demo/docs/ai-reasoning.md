---
title: Reasoning
description: Displays the agent's thinking as it streams.
group: ai-elements
---

<ComponentPreview name="reasoning_demo" compact />

Reasoning is a line for the agent's thinking. It reads "Thinking" and opens while the model thinks, then reads "Thought" and closes when it is done. The thinking itself sits inside, and the line can show how long it took.

Reasoning is built with `Trace` with a `TraceCollapsible` for the thinking.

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
                    <TraceTitle>"Thought"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>{text}</TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Duration

Measure how long the model thinks and show it in a `TraceDescription` after the title.

<ComponentPreview name="reasoning_duration" compact />

```rust
markup! {
    <TraceLine>
        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
        <TraceTitle>"Thought"</TraceTitle>
        <TraceDescription>{format!("{seconds}s")}</TraceDescription>
    </TraceLine>
}
```

## API Reference

Reasoning is built with `Trace`. See the API reference of the Trace page.
