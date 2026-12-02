---
title: Toggle Group
description: A set of two-state buttons that can be toggled on or off.
---

<ComponentPreview name="toggle_group_demo" />

## Usage

```rust
use rustcn::{ToggleGroup, ToggleGroupItem};
```

```rust
markup! {
    <ToggleGroup value={self.value.clone()} on_change={...}>
        <ToggleGroupItem value="a">"A"</ToggleGroupItem>
        <ToggleGroupItem value="b">"B"</ToggleGroupItem>
        <ToggleGroupItem value="c">"C"</ToggleGroupItem>
    </ToggleGroup>
}
```

## Composition

Use the following composition to build a `ToggleGroup`:

```rust
ToggleGroup::new()
    .child(ToggleGroupItem::new())
    .child(ToggleGroupItem::new())
```

## Outline

Use `variant={ToggleVariant::Outline}` for an outline style.

<ComponentPreview name="toggle_group_outline" />

## Size

Use the `size` attribute to change the size of the toggle group.

<ComponentPreview name="toggle_group_sizes" />

## Spacing

Use `spacing` to add spacing between toggle group items. The default is `px(8.)`. Use `spacing={px(0.)}` for connected items.

<ComponentPreview name="toggle_group_spacing" />

## Vertical

Use `orientation={ToggleGroupOrientation::Vertical}` for vertical toggle groups.

<ComponentPreview name="toggle_group_vertical" />

## Disabled

<ComponentPreview name="toggle_group_disabled" />

## Custom

A custom toggle group example.

<ComponentPreview name="toggle_group_font_weight_selector" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `ToggleGroup::value` | `impl IntoIterator<Item = impl Into<SharedString>>` | Empty |
| `ToggleGroup::multiple` | `bool` | `false` |
| `ToggleGroup::on_change` | `impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static` | - |
| `ToggleGroup::variant` | `ToggleVariant::Default \| Outline` | `Default` |
| `ToggleGroup::size` | `ToggleSize::Small \| Default \| Large` | `Default` |
| `ToggleGroup::spacing` | `Pixels` | `px(8.)` |
| `ToggleGroup::orientation` | `ToggleGroupOrientation::Horizontal \| Vertical` | `Horizontal` |
| `ToggleGroup::disabled` | `bool` | `false` |
| `ToggleGroup::id` | `impl Into<ElementId>` | The call site |
| `ToggleGroup::child` | `ToggleGroupItem` | - |
| `ToggleGroupItem::value` | `impl Into<SharedString>` | Empty |
| `ToggleGroupItem::icon` | `IconName \| Icon` | - |
| `ToggleGroupItem::disabled` | `bool` | `false` |
| `ToggleGroupItem::child` | `impl IntoElement` | - |
