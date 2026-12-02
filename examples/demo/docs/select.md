---
title: Select
description: Displays a list of options for the user to pick from—triggered by a button.
---

<ComponentPreview name="select_demo" />

## Usage

```rust
use rustcn::{Select, SelectContent, SelectGroup, SelectItem, SelectTrigger};
```

```rust
markup! {
    <Select
        value={self.value.clone()}
        on_change={...}
        trigger=<SelectTrigger w={px(180.)} placeholder="Theme" />
    >
        <SelectContent>
            <SelectGroup>
                <SelectItem value="light">"Light"</SelectItem>
                <SelectItem value="dark">"Dark"</SelectItem>
                <SelectItem value="system">"System"</SelectItem>
            </SelectGroup>
        </SelectContent>
    </Select>
}
```

## Composition

Use the following composition to build a `Select`:

```rust
Select::new()
    .trigger(SelectTrigger::new())
    .child(
        SelectContent::new()
            .child(
                SelectGroup::new()
                    .child(SelectLabel::new().child("Fruits"))
                    .child(SelectItem::new().value("apple").child("Apple"))
                    .child(SelectItem::new().value("banana").child("Banana")),
            )
            .child(SelectSeparator::new())
            .child(
                SelectGroup::new()
                    .child(SelectLabel::new().child("Vegetables"))
                    .child(SelectItem::new().value("carrot").child("Carrot"))
                    .child(SelectItem::new().value("broccoli").child("Broccoli")),
            ),
    )
```

## Align Item With Trigger

Use `align_item_with_trigger` on `SelectContent` to control whether the selected item aligns with the trigger. When `true` (default), the list opens so the selected item appears over the trigger. When `false`, the list opens below the trigger.

<ComponentPreview name="select_align_item" />

## Groups

Use `SelectGroup`, `SelectLabel`, and `SelectSeparator` to organize items.

<ComponentPreview name="select_groups" />

## Scrollable

A select with many items that scrolls.

<ComponentPreview name="select_scrollable" />

## Disabled

<ComponentPreview name="select_disabled" />

## Invalid

Add the `invalid` attribute to the `Field` component and the `invalid` attribute to the `SelectTrigger` component to show an error state.

```rust
markup! {
    <Field invalid=true>
        <FieldLabel>"Fruit"</FieldLabel>
        <Select value={self.value.clone()} on_change={...} trigger=<SelectTrigger invalid=true />>
            ...
        </Select>
    </Field>
}
```

<ComponentPreview name="select_invalid" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Select::id` | `impl Into<ElementId>` | call site |
| `Select::value` | `Option<SharedString>` | `None` |
| `Select::disabled` | `bool` | `false` |
| `Select::on_change` | `Fn(Option<SharedString>, &mut Window, &mut App)` | - |
| `Select::trigger` | `SelectTrigger` | - |
| `Select::child` | `SelectContent` | - |
| `SelectTrigger::size` | `SelectSize::Default \| Small` | `Default` |
| `SelectTrigger::invalid` | `bool` | `false` |
| `SelectTrigger::placeholder` | `impl Into<SharedString>` | empty |
| `SelectContent::align_item_with_trigger` | `bool` | `true` |
| `SelectContent::child` | `impl Into<SelectEntry>` | - |
| `SelectContent::children` | `impl IntoIterator<Item = impl Into<SelectEntry>>` | - |
| `SelectGroup::child` | `impl Into<SelectEntry>` | - |
| `SelectGroup::children` | `impl IntoIterator<Item = impl Into<SelectEntry>>` | - |
| `SelectLabel::child` | `impl Into<SharedString>` (the text) | empty |
| `SelectItem::value` | `impl Into<SharedString>` | `None` |
| `SelectItem::disabled` | `bool` | `false` |
| `SelectItem::child` | `impl Into<SharedString>` (the label) | empty |
