---
title: Breadcrumb
description: Displays the path to the current resource using a hierarchy of links.
---

<ComponentPreview name="breadcrumb_demo" padding="8" />

## Usage

```rust
use rustcn::{Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbPage, BreadcrumbSeparator};
```

```rust
markup! {
    <Breadcrumb>
        <BreadcrumbItem>
            <BreadcrumbLink on_click={...}>"Home"</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
            <BreadcrumbLink on_click={...}>"Components"</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
            <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
        </BreadcrumbItem>
    </Breadcrumb>
}
```

## Composition

A `Breadcrumb` holds `BreadcrumbItem` and `BreadcrumbSeparator` children. Each item holds a `BreadcrumbLink`, a `BreadcrumbPage` or a `BreadcrumbEllipsis`.

```rust
Breadcrumb::new()
    .child(BreadcrumbItem::new().child(BreadcrumbLink::new().child("Home")))
    .child(BreadcrumbSeparator::new())
    .child(BreadcrumbItem::new().child(BreadcrumbLink::new().child("Components")))
    .child(BreadcrumbSeparator::new())
    .child(BreadcrumbItem::new().child(BreadcrumbPage::new().child("Breadcrumb")))
```

## Basic

A basic breadcrumb with a home link and a components link.

<ComponentPreview name="breadcrumb_basic" />

## Custom separator

Use a custom element as a child of `BreadcrumbSeparator` to create a custom separator.

<ComponentPreview name="breadcrumb_separator" />

## Dropdown

You can compose `BreadcrumbItem` with a `DropdownMenu` to create a dropdown in the breadcrumb.

<ComponentPreview name="breadcrumb_dropdown" />

## Collapsed

We provide a `BreadcrumbEllipsis` component to show a collapsed state when the breadcrumb is too long.

<ComponentPreview name="breadcrumb_ellipsis" padding="8" />

## API Reference

Every part also takes the `Styled` methods, for example `text_color` or `gap_2`.

| Attribute | Type | Default |
| --- | --- | --- |
| `BreadcrumbLink::id` | `impl Into<ElementId>` | call site |
| `BreadcrumbLink::on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `BreadcrumbSeparator::child` | `impl IntoElement` | a chevron right icon |
| `Breadcrumb::child` | `impl IntoElement` | - |
| `Breadcrumb::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `BreadcrumbItem::child` | `impl IntoElement` | - |
| `BreadcrumbItem::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `BreadcrumbLink::child` | `impl IntoElement` | - |
| `BreadcrumbLink::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `BreadcrumbPage::child` | `impl IntoElement` | - |
| `BreadcrumbPage::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
