---
title: Suggestion
description: A short prompt you can send to the agent in one click.
group: ai-elements
---

<ComponentPreview name="suggestion_demo" compact />

Suggestion is a prompt you send without typing. Each one is a `Button` with the prompt as its label. Put a row of them above the Prompt Input.

## Usage

```rust
use rustcn::{Button, ButtonSize, ButtonVariant};
```

```rust
markup! {
    <div id="suggestions" flex gap_2 overflow_x_scroll>
        for (ix, suggestion) in suggestions.into_iter().enumerate() {
            <Button
                id={("suggestion", ix)}
                variant={ButtonVariant::Outline}
                size={ButtonSize::Small}
                flex_none
                on_click={move |_, window, cx| send(suggestion, window, cx)}
            >
                {suggestion}
            </Button>
        }
    </div>
}
```

## Scrolling

The row scrolls sideways when the suggestions do not fit. `flex_none` keeps each label on one line.
