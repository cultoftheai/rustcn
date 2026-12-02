---
title: Collapsible
description: An interactive component which expands/collapses a panel.
---

<ComponentPreview name="collapsible_demo" />

## Usage

```rust
use rustcn::{Collapsible, CollapsibleContent, CollapsibleTrigger};
```

```rust
markup! {
    <Collapsible>
        <CollapsibleTrigger open={self.open} on_open_change={...}>
            "Can I use this in my project?"
        </CollapsibleTrigger>
        <CollapsibleContent open={self.open}>
            "Yes. Free to use for personal and commercial projects. No attribution required."
        </CollapsibleContent>
    </Collapsible>
}
```

## Composition

A `Collapsible` holds a `CollapsibleTrigger` and a `CollapsibleContent`. They can sit anywhere inside it. Keep `open` in your view and pass it to both parts.

```rust
Collapsible::new()
    .child(CollapsibleTrigger::new().open(open).child(...))
    .child(CollapsibleContent::new().open(open).child(...))
```

## Controlled State

Use the `open` and `on_open_change` attributes to control the state.

```rust
struct Example {
    open: bool,
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Collapsible>
                <CollapsibleTrigger
                    open={self.open}
                    on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                >
                    "Toggle"
                </CollapsibleTrigger>
                <CollapsibleContent open={self.open}>"Content"</CollapsibleContent>
            </Collapsible>
        }
    }
}
```

## Basic

<ComponentPreview name="collapsible_basic" />

## Settings Panel

Use a trigger button to reveal additional settings.

<ComponentPreview name="collapsible_settings" />

## File Tree

Use nested collapsibles to build a file tree. In a conversation, this is the File Tree pattern.

<ComponentPreview name="collapsible_file_tree" />

## API Reference

Every part also takes the `Styled` attributes.

| Attribute | Type | Default |
| --- | --- | --- |
| `CollapsibleTrigger::id` | `impl Into<ElementId>` | call site |
| `CollapsibleTrigger::open` | `bool` | `false` |
| `CollapsibleTrigger::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `CollapsibleTrigger::child` | `impl IntoElement` | - |
| `CollapsibleContent::open` | `bool` | `false` |
| `CollapsibleContent::child` | `impl IntoElement` | - |
| `Collapsible::child` | `impl IntoElement` | - |
