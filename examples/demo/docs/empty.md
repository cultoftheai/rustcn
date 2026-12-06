---
title: Empty
description: Use the Empty component to display an empty state.
---

<ComponentPreview name="empty_demo" height="384" padding="0" />

## Usage

```rust
use rustcn::{
    Button, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia,
    EmptyMediaVariant, EmptyTitle, Icon, IconName,
};
```

```rust
markup! {
    <Empty>
        <EmptyHeader>
            <EmptyMedia variant={EmptyMediaVariant::Icon}>
                {Icon::new(IconName::FolderCode)}
            </EmptyMedia>
            <EmptyTitle>"No data"</EmptyTitle>
            <EmptyDescription>"No data found"</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
            <Button>"Add data"</Button>
        </EmptyContent>
    </Empty>
}
```

## Composition

Use the following composition to build an `Empty` state:

```rust
Empty::new()
    .child(
        EmptyHeader::new()
            .child(EmptyMedia::new())
            .child(EmptyTitle::new())
            .child(EmptyDescription::new()),
    )
    .child(EmptyContent::new())
```

## Outline

Use the `border_1` attribute to create an outline empty state. The border is dashed.

<ComponentPreview name="empty_outline" height="384" />

## Background

Use the `bg` attribute to add a background to the empty state.

<ComponentPreview name="empty_background" height="384" padding="0" />

## Avatar

Use the `EmptyMedia` component to display an avatar in the empty state.

<ComponentPreview name="empty_avatar" height="384" padding="0" />

## Avatar Group

Use the `EmptyMedia` component to display an avatar group in the empty state.

<ComponentPreview name="empty_avatar_group" height="384" padding="0" />

## InputGroup

You can add an `InputGroup` component to the `EmptyContent` component.

<ComponentPreview name="empty_input_group" height="384" padding="0" />

## API Reference

Every part takes the style attributes, such as `border_1`, `bg` and `max_w`.

| Attribute | Type | Default |
| --- | --- | --- |
| `Empty::child` | `impl IntoElement` | - |
| `EmptyHeader::child` | `impl IntoElement` | - |
| `EmptyMedia::variant` | `EmptyMediaVariant::Default \| Icon` | `Default` |
| `EmptyMedia::child` | `impl IntoElement` | - |
| `EmptyTitle::child` | `impl IntoElement` | - |
| `EmptyDescription::child` | `impl IntoElement` | - |
| `EmptyContent::child` | `impl IntoElement` | - |
