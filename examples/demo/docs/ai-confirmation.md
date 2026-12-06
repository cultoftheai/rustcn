---
title: Confirmation
description: Asks for approval before a tool runs.
group: ai-elements
---

<ComponentPreview name="confirmation_demo" compact />

Confirmation asks the person for a yes or no before a tool runs. The question is an `Item` with Deny and Approve buttons. Once the person answers, the call becomes a `TraceLine`.

## Usage

Confirmation is built with the `Item` and `Button` components.

```rust
use rustcn::{
    Button, ButtonSize, ButtonVariant, Icon, IconName, Item, ItemActions, ItemContent,
    ItemDescription, ItemMedia, ItemMediaVariant, ItemSize, ItemTitle, ItemVariant,
};
```

```rust
markup! {
    <Item variant={ItemVariant::Outline} size={ItemSize::Small}>
        <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Terminal)}</ItemMedia>
        <ItemContent>
            <ItemTitle>"Run rm -rf dist?"</ItemTitle>
            <ItemDescription>"The command runs in this project."</ItemDescription>
        </ItemContent>
        <ItemActions>
            <Button size={ButtonSize::Small} variant={ButtonVariant::Outline} on_click={deny}>
                "Deny"
            </Button>
            <Button size={ButtonSize::Small} on_click={approve}>
                "Approve"
            </Button>
        </ItemActions>
    </Item>
}
```
