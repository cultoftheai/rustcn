---
title: Pagination
description: Pagination with page navigation, next and previous links.
---

<ComponentPreview name="pagination_demo" />

## Usage

```rust
use rustcn::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem,
    PaginationLink, PaginationNext, PaginationPrevious,
};
```

```rust
markup! {
    <Pagination>
        <PaginationContent>
            <PaginationItem>
                <PaginationPrevious on_click={...} />
            </PaginationItem>
            <PaginationItem>
                <PaginationLink on_click={...}>"1"</PaginationLink>
            </PaginationItem>
            <PaginationItem>
                <PaginationLink on_click={...} active=true>"2"</PaginationLink>
            </PaginationItem>
            <PaginationItem>
                <PaginationLink on_click={...}>"3"</PaginationLink>
            </PaginationItem>
            <PaginationItem>
                <PaginationEllipsis />
            </PaginationItem>
            <PaginationItem>
                <PaginationNext on_click={...} />
            </PaginationItem>
        </PaginationContent>
    </Pagination>
}
```

## Composition

A `Pagination` holds a `PaginationContent`. The content holds `PaginationItem` children. Each item holds a `PaginationPrevious`, a `PaginationLink`, a `PaginationEllipsis` or a `PaginationNext`.

```rust
Pagination::new().child(
    PaginationContent::new()
        .child(PaginationItem::new().child(PaginationPrevious::new()))
        .child(PaginationItem::new().child(PaginationLink::new().child("1")))
        .child(PaginationItem::new().child(PaginationEllipsis::new()))
        .child(PaginationItem::new().child(PaginationNext::new())),
)
```

## Simple

A simple pagination with only page numbers.

<ComponentPreview name="pagination_simple" />

## Icons Only

Use just the previous and next buttons without page numbers. This is useful for data tables with a rows per page selector.

<ComponentPreview name="pagination_icons_only" />

## API Reference

Every part also takes the `Styled` methods, for example `gap_2` or `w_auto`.

| Attribute | Type | Default |
| --- | --- | --- |
| `PaginationLink::id` | `impl Into<ElementId>` | call site |
| `PaginationLink::active` | `bool` | `false` |
| `PaginationLink::size` | `ButtonSize` | `ButtonSize::Icon` |
| `PaginationLink::on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `PaginationLink::child` | `impl IntoElement` | - |
| `PaginationLink::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `PaginationPrevious::id` | `impl Into<ElementId>` | call site |
| `PaginationPrevious::text` | `impl Into<SharedString>` | `"Previous"` |
| `PaginationPrevious::on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `PaginationNext::id` | `impl Into<ElementId>` | call site |
| `PaginationNext::text` | `impl Into<SharedString>` | `"Next"` |
| `PaginationNext::on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `Pagination::child` | `impl IntoElement` | - |
| `Pagination::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `PaginationContent::child` | `impl IntoElement` | - |
| `PaginationContent::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `PaginationItem::child` | `impl IntoElement` | - |
| `PaginationItem::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
