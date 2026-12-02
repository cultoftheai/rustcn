---
title: Radio Group
description: A set of checkable buttons—known as radio buttons—where no more than one of the buttons can be checked at a time.
---

<ComponentPreview name="radio_group_demo" />

## Usage

```rust
use rustcn::{RadioGroup, RadioGroupItem};
```

```rust
markup! {
    <RadioGroup value={self.value.clone()} on_change={...}>
        <RadioGroupItem value="option-one">"Option One"</RadioGroupItem>
        <RadioGroupItem value="option-two">"Option Two"</RadioGroupItem>
    </RadioGroup>
}
```

## Composition

A `RadioGroup` holds `RadioGroupItem` children. Each item shows its radio button followed by its children, which are its label. A click on the item checks it. The group checks the item whose value is `value` and reports clicks with `on_change`.

```rust
RadioGroup::new()
    .child(RadioGroupItem::new())
    .child(RadioGroupItem::new())
```

## Description

Radio group items with a description using the `FieldContent`, `FieldLabel` and `FieldDescription` components.

<ComponentPreview name="radio_group_description" />

## Choice Card

Use `FieldLabel` to wrap the entire `Field` for a clickable card-style selection. Set `checked` on the `FieldLabel` of the selected card.

<ComponentPreview name="radio_group_choice_card" />

## Fieldset

Use `FieldSet` and `FieldLegend` to group radio items with a label and description.

<ComponentPreview name="radio_group_fieldset" />

## Disabled

Use the `disabled` attribute on `RadioGroup` to disable all items, or on a `RadioGroupItem` to disable one item.

<ComponentPreview name="radio_group_disabled" />

## Invalid

Use the `invalid` attribute on `RadioGroupItem` and a destructive `text_color` on the item to show validation errors.

<ComponentPreview name="radio_group_invalid" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `RadioGroup::value` | `impl Into<SharedString>` | Empty |
| `RadioGroup::on_change` | `impl Fn(SharedString, &mut Window, &mut App) + 'static` | - |
| `RadioGroup::disabled` | `bool` | `false` |
| `RadioGroup::id` | `impl Into<ElementId>` | The call site |
| `RadioGroup::child` | `RadioGroupItem` | - |
| `RadioGroup::children` | `impl IntoIterator<Item = RadioGroupItem>` | - |
| `RadioGroupItem::value` | `impl Into<SharedString>` | Empty |
| `RadioGroupItem::disabled` | `bool` | `false` |
| `RadioGroupItem::invalid` | `bool` | `false` |
| `RadioGroupItem::child` | `impl IntoElement` | - |
| `RadioGroupItem::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
