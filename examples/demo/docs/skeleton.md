---
title: Skeleton
description: Use to show a placeholder while content is loading.
---

<ComponentPreview name="skeleton_demo" />

## Usage

```rust
use rustcn::Skeleton;
```

```rust
markup! {
    <Skeleton h={px(20.)} w={px(100.)} rounded_full />
}
```

## Avatar

<ComponentPreview name="skeleton_avatar" />

## Card

<ComponentPreview name="skeleton_card" />

## Text

<ComponentPreview name="skeleton_text" />

## Form

<ComponentPreview name="skeleton_form" />

## Table

<ComponentPreview name="skeleton_table" />

## API Reference

The `Skeleton` component takes the style attributes, such as `h_4`, `w_full` and `rounded_full`.

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | The call site |
