---
title: Table
description: A responsive table component.
---

<ComponentPreview name="table_demo" />

## Usage

```rust
use rustcn::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
```

```rust
markup! {
    <Table caption="A list of your recent invoices.">
        <TableHeader>
            <TableRow>
                <TableHead w={px(100.)}>"Invoice"</TableHead>
                <TableHead>"Status"</TableHead>
                <TableHead>"Method"</TableHead>
                <TableHead justify_end>"Amount"</TableHead>
            </TableRow>
        </TableHeader>
        <TableBody>
            <TableRow>
                <TableCell w={px(100.)} font_weight={FontWeight::MEDIUM}>"INV001"</TableCell>
                <TableCell>"Paid"</TableCell>
                <TableCell>"Credit Card"</TableCell>
                <TableCell justify_end>"$250.00"</TableCell>
            </TableRow>
        </TableBody>
    </Table>
}
```

## Composition

A `Table` holds a `TableHeader`, a `TableBody` and an optional `TableFooter`. Each of them holds `TableRow` children, and each row holds `TableHead` or `TableCell` children. The `caption` attribute shows a caption below the table.

```rust
Table::new()
    .caption("A list of your recent invoices.")
    .child(TableHeader::new().child(TableRow::new().child(TableHead::new().child("Invoice"))))
    .child(TableBody::new().child(TableRow::new().child(TableCell::new().child("INV001"))))
    .child(TableFooter::new().child(TableRow::new().child(TableCell::new().child("Total"))))
```

## Footer

Use `TableFooter` to add a footer to the table.

<ComponentPreview name="table_footer" />

## Actions

A table showing actions for each row using a `DropdownMenu` component.

<ComponentPreview name="table_actions" />

## Data Table

You can use the `Table` component to build more complex data tables. Combine it with plain Rust code that sorts, filters and pages the rows to create tables with sorting, filtering and pagination.

See the Data Table page for more information.

## API Reference

Cells without a width share the width of their row equally. A cell with a `w` keeps that width: set the same width on every cell of its column. Cells are flex rows: use `justify_end` to align their content to the right.

| Attribute | Type | Default |
| --- | --- | --- |
| `Table::caption` | `impl IntoElement` | - |
| `Table::child` | `impl IntoElement` | - |
| `TableHeader::child` | `TableRow` | - |
| `TableBody::child` | `TableRow` | - |
| `TableFooter::child` | `TableRow` | - |
| `TableRow::id` | `impl Into<ElementId>` | call site |
| `TableRow::selected` | `bool` | `false` |
| `TableRow::expanded` | `bool` | `false` |
| `TableRow::child` | `impl IntoElement` | - |
| `TableHead::child` | `impl IntoElement` | - |
| `TableCell::child` | `impl IntoElement` | - |
| `TableCell::col_span` | `usize` | `1` |
