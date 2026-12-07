---
title: Sources
description: Displays the links the agent used for a reply.
group: ai-elements
---

<ComponentPreview name="sources_demo" compact />

Sources is a line that lists the links the agent used for a reply. It says how many there are, like "Used 3 sources", and opens into a link for each one.

Sources is built with `Trace` with a `TraceCollapsible` for the list.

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
                    <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                    <TraceTitle>{format!("Used {} sources", sources.len())}</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    for (ix, &(title, url)) in sources.iter().enumerate() {
                        <TraceLine id={("source", ix)} on_click={move |_, _, cx| cx.open_url(url)}>
                            <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                            <TraceTitle>{title}</TraceTitle>
                            <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
                        </TraceLine>
                    }
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Accessibility

- Each source is a `TraceLine` with an `on_click` that opens the page in the browser.
- The arrow-up-right icon says that the line opens a page.
- The count in the trigger, like "Used 3 sources", tells the reader what opens before they open it.

## API Reference

Sources is built with `Trace`. See the API reference of the Trace page.
