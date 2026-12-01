---
title: Accordion
description: A vertically stacked set of interactive headings that each reveal a section of content.
---

<ComponentPreview name="accordion_demo" />

## Usage

```rust
use rustcn::{Accordion, AccordionItem};
```

```rust
markup! {
    <Accordion value={self.value.clone()} on_change={...}>
        <AccordionItem value="item-1" trigger="Is it styled?">
            "Yes. It comes with default styles that match the other components."
        </AccordionItem>
    </Accordion>
}
```

## Composition

An `Accordion` holds `AccordionItem` children. Each item takes its heading in the `trigger` attribute and its content as children. The accordion shows the items whose value is in `value` and reports clicks with `on_change`.

## Basic

A basic accordion that shows one item at a time. The first item is open because its value is in `value`.

<ComponentPreview name="accordion_basic" />

## Multiple

Use the `multiple` attribute to allow multiple items to be open at the same time.

<ComponentPreview name="accordion_multiple" />

## Disabled

Use the `disabled` attribute on `AccordionItem` to disable individual items.

<ComponentPreview name="accordion_disabled" />

## Borders

Add `border_1`, `border_color` and `rounded` to the `Accordion` and `px_4` to each `AccordionItem`. Every item except the last one already has a bottom border.

<ComponentPreview name="accordion_borders" />

## Card

Wrap the `Accordion` in a `Card` component.

<ComponentPreview name="accordion_card" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Accordion::id` | `impl Into<ElementId>` | call site |
| `Accordion::value` | `impl IntoIterator<Item = impl Into<SharedString>>` | empty |
| `Accordion::multiple` | `bool` | `false` |
| `Accordion::on_change` | `Fn(Vec<SharedString>, &mut Window, &mut App)` | - |
| `Accordion::child` | `AccordionItem` | - |
| `Accordion::children` | `impl IntoIterator<Item = AccordionItem>` | - |
| `AccordionItem::value` | `impl Into<SharedString>` | empty |
| `AccordionItem::trigger` | `impl IntoElement` | - |
| `AccordionItem::disabled` | `bool` | `false` |
| `AccordionItem::child` | `impl IntoElement` | - |
| `AccordionItem::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
