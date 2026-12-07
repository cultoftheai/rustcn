---
title: Context
description: How much of the context window the conversation has used.
group: ai-elements
---

<ComponentPreview name="context_demo" compact />

Context shows how much of the model's context window the conversation has used. It is a `HoverCard` with a `Progress` bar.

## Usage

```rust
use std::time::Duration;
use rustcn::{Button, ButtonSize, ButtonVariant, HoverCard, Progress};
```

```rust
markup! {
    <HoverCard
        delay={Duration::from_millis(10)}
        close_delay={Duration::from_millis(100)}
        gap_3
        trigger=<Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>
            {format!("{percent}% context")}
        </Button>
    >
        <div flex items_center justify_between gap_3>
            <div font_weight={FontWeight::MEDIUM}>"Context"</div>
            <div text_color={cx.theme().muted_foreground}>{format!("{used} / {limit}")}</div>
        </div>
        <Progress value={percent} />
    </HoverCard>
}
```
