---
title: Native Select
description: A styled native HTML select element with consistent design system integration.
---

<Callout>
  For a styled select component, see the `Select` component.
</Callout>

<ComponentPreview name="native_select_demo" />

## Usage

```rust
use rustcn::{NativeSelect, NativeSelectOptGroup, NativeSelectOption};
```

```rust
markup! {
    <NativeSelect value={self.value.clone()} on_change={...}>
        <NativeSelectOption value="">"Select a fruit"</NativeSelectOption>
        <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
        <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
        <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
        <NativeSelectOption value="pineapple">"Pineapple"</NativeSelectOption>
    </NativeSelect>
}
```

## Composition

Options placed directly under `NativeSelect` (no `NativeSelectOptGroup`). Use `NativeSelectOptGroup` to organize options into categories.

```rust
NativeSelect::new()
    .child(NativeSelectOption::new().value("").child("Select a fruit"))
    .child(
        NativeSelectOptGroup::new()
            .label("Fruits")
            .child(NativeSelectOption::new().value("apple").child("Apple"))
            .child(NativeSelectOption::new().value("banana").child("Banana")),
    )
```

## Groups

Use `NativeSelectOptGroup` to organize options into categories.

<ComponentPreview name="native_select_groups" />

## Disabled

Add the `disabled` attribute to the `NativeSelect` component to disable the select.

<ComponentPreview name="native_select_disabled" />

## Invalid

Use the `invalid` attribute to show validation errors and the `invalid` attribute on the `Field` component for styling.

<ComponentPreview name="native_select_invalid" />

## Native Select vs Select

Use `NativeSelect` for native browser behavior, better performance, or mobile-optimized dropdowns.

Use `Select` for custom styling, animations, or complex interactions.

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `NativeSelect::id` | `impl Into<ElementId>` | call site |
| `NativeSelect::value` | `impl Into<SharedString>` | empty |
| `NativeSelect::size` | `NativeSelectSize::Default \| Small` | `Default` |
| `NativeSelect::disabled` | `bool` | `false` |
| `NativeSelect::invalid` | `bool` | `false` |
| `NativeSelect::on_change` | `Fn(SharedString, &mut Window, &mut App)` | - |
| `NativeSelect::child` | `impl Into<NativeSelectChild>` | - |
| `NativeSelect::children` | `impl IntoIterator<Item = impl Into<NativeSelectChild>>` | - |
| `NativeSelectOption::value` | `impl Into<SharedString>` | empty |
| `NativeSelectOption::disabled` | `bool` | `false` |
| `NativeSelectOption::child` | `impl Into<SharedString>` (the label) | empty |
| `NativeSelectOptGroup::label` | `impl Into<SharedString>` | empty |
| `NativeSelectOptGroup::disabled` | `bool` | `false` |
| `NativeSelectOptGroup::child` | `NativeSelectOption` | - |
| `NativeSelectOptGroup::children` | `impl IntoIterator<Item = NativeSelectOption>` | - |
