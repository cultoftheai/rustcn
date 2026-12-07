---
title: Stack Trace
description: Displays a failed tool call and its stack frames.
group: ai-elements
---

<ComponentPreview name="stack_trace_demo" compact />

Stack Trace is a line for a tool call that failed. The error is the title, like "Failed: TypeError". Open it for the stack frames, which can link to the file and line.

Stack Trace is built with `Trace` with a `TraceCollapsible` for the frames.

## Usage

```rust
use rustcn::{
    Icon, IconName, Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger,
    TraceIcon, TraceLine, TraceStatus, TraceTitle,
};
```

```rust
let mut lines = stack.lines().map(str::trim);
let error = lines.next().unwrap_or_default();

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
                <TraceLine status={TraceStatus::Error}>
                    <TraceIcon>{Icon::new(IconName::CircleX)}</TraceIcon>
                    <TraceTitle>{format!("Failed: {error}")}</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <div
                    flex flex_col gap_2 p_3
                    rounded={theme.radius_md}
                    bg={theme.muted}
                    font_family={theme.font_mono.clone()}
                    text_size={theme.text_xs}
                >
                    <div text_color={theme.destructive}>{error}</div>
                    <div flex flex_col>
                        for frame in lines {
                            if frame.contains("node_modules") {
                                <div>{frame}</div>
                            } else {
                                <div text_color={theme.foreground}>{frame}</div>
                            }
                        }
                    </div>
                </div>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

The title truncates, so repeat the full error at the top of the content. Frames from `node_modules` stay muted, so your own frames stand out.

## Frame Links

Turn your own frames into lines with an `on_click` that opens the file at the line. Fold the framework frames into a collapsible line of their own, so the frames you can fix come first.

<ComponentPreview name="stack_trace_frames" compact />

## API Reference

Stack Trace is built with `Trace`. See the API reference of the Trace page.
