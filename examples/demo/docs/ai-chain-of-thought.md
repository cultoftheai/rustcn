---
title: Chain of Thought
description: Displays a summary that expands into the steps an agent took.
group: ai-elements
---

<ComponentPreview name="chain_of_thought_demo" compact />

Chain of Thought is a summary line that expands into the steps an agent took. The summary says what happened, like "Researched in 3 steps". The steps sit inside it, each one a line of its own.

Chain of Thought is built with `Trace` with a `TraceCollapsible` for the summary.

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
                    <TraceTitle>"Researched in 3 steps"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>"Read the build log for dpl_8Kx2"</TraceTitle>
                    </TraceLine>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>"Searched the web for next.js image cache key"</TraceTitle>
                    </TraceLine>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>"Searched the code for cacheKey"</TraceTitle>
                    </TraceLine>
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Steps

Each step is a `TraceLine`. Set its `status` and write the title in the matching tense.

| Step | `status` | Title |
| --- | --- | --- |
| Running | `TraceStatus::Running` | Searching for … |
| Done, with detail | `TraceStatus::Done` (the default) | Searched for … |
| Done, links out | `TraceStatus::Done` (the default) | Read the Image component docs |
| Failed | `TraceStatus::Error` | Failed to search for … |

Keep the open state of every step in your view, next to the open state of the summary. Steps keep their open state when the summary closes.

## Search Results

When a step runs a web search, show the results as a `Badge` for each hostname in the step's content.

```rust
markup! {
    <TraceCollapsibleContent flex flex_wrap gap_1p5>
        for (ix, result) in results.iter().enumerate() {
            <Badge id={("result", ix)} variant={BadgeVariant::Secondary}>{result.host.clone()}</Badge>
        }
    </TraceCollapsibleContent>
}
```

## API Reference

Chain of Thought has no attributes of its own. See the Trace page for the attributes of every part.
