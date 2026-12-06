---
title: Inline Citation
description: A source in the sentence that opens on hover.
group: ai-elements
---

<ComponentPreview name="inline_citation_demo" compact />

Inline Citation is a source that sits in the sentence it supports. It is a `HoverCard` on a `Button`.

To show a list of sources after the reply, use Sources.

## Usage

```rust
use std::time::Duration;

use rustcn::{Button, ButtonSize, ButtonVariant, HoverCard};
```

```rust
markup! {
    <HoverCard
        delay={Duration::from_millis(10)}
        close_delay={Duration::from_millis(100)}
        flex
        flex_col
        gap_1
        trigger=<Button variant={ButtonVariant::Secondary} size={ButtonSize::ExtraSmall}>{hostname}</Button>
    >
        <div font_weight={FontWeight::MEDIUM}>{title}</div>
        <div id="source-link" cursor_pointer on_click={move |_, _, cx| cx.open_url(url)}>
            {hostname}
        </div>
    </HoverCard>
}
```
