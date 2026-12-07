---
title: Checkpoint
description: Marks a point in the conversation you can return to.
group: ai-elements
---

<ComponentPreview name="checkpoint_demo" compact />

Checkpoint is a point in the conversation you can return to. It is a `Marker` after a turn, with a Restore button. Restore keeps that turn and drops every message after it.

## Usage

Render a marker after the turn, with a button that restores it.

```rust
use rustcn::{Button, ButtonSize, ButtonVariant, Marker, MarkerVariant};
```

```rust
markup! {
    <Marker variant={MarkerVariant::Separator}>
        <div flex items_center gap_2>
            {label}
            <Button
                variant={ButtonVariant::Outline}
                size={ButtonSize::ExtraSmall}
                on_click={restore}
            >
                "Restore"
            </Button>
        </div>
    </Marker>
}
```

See the Separator section of the `Marker` page.
