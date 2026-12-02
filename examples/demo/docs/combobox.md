---
title: Combobox
description: Autocomplete input with a list of suggestions.
---

<ComponentPreview name="combobox_demo" />

## Usage

```rust
use rustcn::{Combobox, ComboboxContent, ComboboxInput, ComboboxItem};
```

```rust
markup! {
    <Combobox
        value={self.value.clone()}
        on_change={...}
        input=<ComboboxInput placeholder="Select a framework" />
    >
        <ComboboxContent empty="No items found.">
            <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
            <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
            <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
            <ComboboxItem value="Remix">"Remix"</ComboboxItem>
            <ComboboxItem value="Astro">"Astro"</ComboboxItem>
        </ComboboxContent>
    </Combobox>
}
```

## Composition

A single-line input and a flat list.

```rust
Combobox::new()
    .input(ComboboxInput::new())
    .child(
        ComboboxContent::new()
            .empty("No items found.")
            .child(ComboboxItem::new().value("Next.js").child("Next.js"))
            .child(ComboboxItem::new().value("SvelteKit").child("SvelteKit")),
    )
```

Multi-select with `multiple` and `ComboboxChips`: the chips show the selected values before the text input.

```rust
Combobox::new()
    .multiple(true)
    .chips(ComboboxChips::new())
    .child(
        ComboboxContent::new()
            .empty("No items found.")
            .child(ComboboxItem::new().value("Next.js").child("Next.js"))
            .child(ComboboxItem::new().value("SvelteKit").child("SvelteKit")),
    )
```

Nested items per group, with a label and a separator between groups.

```rust
ComboboxContent::new()
    .child(
        ComboboxGroup::new()
            .child(ComboboxLabel::new().child("Americas"))
            .child(ComboboxItem::new().value("New York").child("New York"))
            .child(ComboboxItem::new().value("Toronto").child("Toronto"))
            .child(ComboboxSeparator::new()),
    )
    .child(
        ComboboxGroup::new()
            .child(ComboboxLabel::new().child("Europe"))
            .child(ComboboxItem::new().value("London").child("London"))
            .child(ComboboxItem::new().value("Paris").child("Paris")),
    )
```

## Custom Items

Give each `ComboboxItem` a `value` and a label when your items are objects. The label is what the input shows and what the filter matches.

```rust
struct Framework {
    label: &'static str,
    value: &'static str,
}

const FRAMEWORKS: [Framework; 3] = [
    Framework { label: "Next.js", value: "next" },
    Framework { label: "SvelteKit", value: "sveltekit" },
    Framework { label: "Nuxt", value: "nuxt" },
];

markup! {
    <Combobox
        value={self.value.clone()}
        on_change={...}
        input=<ComboboxInput placeholder="Select a framework" />
    >
        <ComboboxContent empty="No items found.">
            for framework in FRAMEWORKS {
                <ComboboxItem value={framework.value}>{framework.label}</ComboboxItem>
            }
        </ComboboxContent>
    </Combobox>
}
```

## Multiple Selection

Use `multiple` with chips for multi-select behavior.

```rust
markup! {
    <Combobox
        multiple=true
        value={self.value.clone()}
        on_change={...}
        chips=<ComboboxChips placeholder="Add framework" />
    >
        <ComboboxContent empty="No items found.">
            <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
            <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
            <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
            <ComboboxItem value="Remix">"Remix"</ComboboxItem>
            <ComboboxItem value="Astro">"Astro"</ComboboxItem>
        </ComboboxContent>
    </Combobox>
}
```

## Basic

A simple combobox with a list of frameworks.

<ComponentPreview name="combobox_basic" />

## Multiple

A combobox with multiple selection using `multiple` and `ComboboxChips`.

<ComponentPreview name="combobox_multiple" />

## Clear Button

Use the `show_clear` attribute to show a clear button.

<ComponentPreview name="combobox_clear" />

## Groups

Use `ComboboxGroup` and `ComboboxSeparator` to group items.

<ComponentPreview name="combobox_groups" />

## Custom Items

You can render a custom component inside `ComboboxItem` with the `content` attribute.

<ComponentPreview name="combobox_custom" />

## Invalid

Use the `invalid` attribute to make the combobox invalid.

<ComponentPreview name="combobox_invalid" />

## Disabled

Use the `disabled` attribute to disable the combobox.

<ComponentPreview name="combobox_disabled" />

## Auto Highlight

Use the `auto_highlight` attribute to automatically highlight the first item on filter.

<ComponentPreview name="combobox_auto_highlight" />

## Popup

You can trigger the combobox from a button with the `trigger` attribute and a `ComboboxTrigger`. Move the `ComboboxInput` inside the `ComboboxContent` with its `input` attribute.

<ComponentPreview name="combobox_popup" />

## Input Group

You can add an addon to the combobox by using the `InputGroupAddon` component inside the `ComboboxInput`.

<ComponentPreview name="combobox_input_group" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Combobox::id` | `impl Into<ElementId>` | call site |
| `Combobox::value` | `impl IntoIterator<Item = impl Into<SharedString>>` | empty |
| `Combobox::multiple` | `bool` | `false` |
| `Combobox::auto_highlight` | `bool` | `false` |
| `Combobox::on_change` | `Fn(Vec<SharedString>, &mut Window, &mut App)` | - |
| `Combobox::input` | `ComboboxInput` | a default input |
| `Combobox::chips` | `ComboboxChips` | - |
| `Combobox::trigger` | `ComboboxTrigger` | - |
| `Combobox::child` | `ComboboxContent` | - |
| `ComboboxInput::placeholder` | `impl Into<SharedString>` | empty |
| `ComboboxInput::show_trigger` | `bool` | `true` |
| `ComboboxInput::show_clear` | `bool` | `false` |
| `ComboboxInput::disabled` | `bool` | `false` |
| `ComboboxInput::invalid` | `bool` | `false` |
| `ComboboxInput::child` | `InputGroupAddon` | - |
| `ComboboxChips::placeholder` | `impl Into<SharedString>` | empty |
| `ComboboxChips::show_remove` | `bool` | `true` |
| `ComboboxChips::disabled` | `bool` | `false` |
| `ComboboxChips::invalid` | `bool` | `false` |
| `ComboboxContent::empty` | `impl Into<SharedString>` | empty |
| `ComboboxContent::input` | `ComboboxInput` | - |
| `ComboboxContent::align_offset` | `Pixels` | `px(0.)` |
| `ComboboxContent::child` | `impl Into<ComboboxEntry>` | - |
| `ComboboxContent::children` | `impl IntoIterator<Item = impl Into<ComboboxEntry>>` | - |
| `ComboboxGroup::child` | `impl Into<ComboboxEntry>` | - |
| `ComboboxGroup::children` | `impl IntoIterator<Item = impl Into<ComboboxEntry>>` | - |
| `ComboboxLabel::child` | `impl Into<SharedString>` (the text) | empty |
| `ComboboxItem::value` | `impl Into<SharedString>` | empty |
| `ComboboxItem::disabled` | `bool` | `false` |
| `ComboboxItem::child` | `impl Into<SharedString>` (the label) | empty |
| `ComboboxItem::content` | `impl IntoElement` | the label |
