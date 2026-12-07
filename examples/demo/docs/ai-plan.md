---
title: Plan
description: Displays the steps the agent plans to take, and how far it has got.
group: ai-elements
---

<ComponentPreview name="plan_demo" compact />

Plan is the list of steps the agent decides on before it starts, such as the steps of a migration. Each step is done, running or pending, and the title counts how many are done.

Plan is built with `Trace` with a `TraceCollapsible` for the plan.

When the steps are not known up front, use Task instead.

## Usage

```rust
use rustcn::{
    Icon, IconName, Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger,
    TraceDescription, TraceIcon, TraceLine, TraceStatus, TraceTitle,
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
                <TraceLine status={TraceStatus::Running}>
                    <TraceIcon>{Icon::new(IconName::Route)}</TraceIcon>
                    <TraceTitle>"Plan: migrate to Base UI"</TraceTitle>
                    <TraceDescription>"2 of 5 done"</TraceDescription>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>"Replace the Radix imports"</TraceTitle>
                    </TraceLine>
                    <TraceLine status={TraceStatus::Running}>
                        <TraceIcon>{Icon::new(IconName::CircleDot)}</TraceIcon>
                        <TraceTitle>"Rename asChild to render"</TraceTitle>
                    </TraceLine>
                    <TraceLine status={TraceStatus::Pending}>
                        <TraceIcon>{Icon::new(IconName::Circle)}</TraceIcon>
                        <TraceTitle>"Run the type checker"</TraceTitle>
                    </TraceLine>
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Details

Put a description above the steps, inside `TraceCollapsibleContent`.

<ComponentPreview name="plan_description" compact />

## API Reference

Plan is built with `Trace`. See the Trace page for its attributes.
