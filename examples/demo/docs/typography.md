---
title: Typography
description: Styles for headings, paragraphs, lists, etc.
---

rustcn ships the styles of this page as the `Typography` component. Pick a style with the `variant` attribute, and add spacing and width with the style attributes.

<ComponentPreview name="typography_demo" compact />

## Usage

```rust
use rustcn::{Typography, TypographyVariant};
```

```rust
markup! {
    <Typography variant={TypographyVariant::H1}>
        "Taxing Laughter: The Joke Tax Chronicles"
    </Typography>
}
```

## h1

<ComponentPreview name="typography_h1" />

## h2

<ComponentPreview name="typography_h2" />

## h3

<ComponentPreview name="typography_h3" />

## h4

<ComponentPreview name="typography_h4" />

## p

<ComponentPreview name="typography_p" />

## blockquote

<ComponentPreview name="typography_blockquote" />

## table

The table is built with `div` rows and cells.

<ComponentPreview name="typography_table" />

## list

The list is built with `div` rows and a bullet column.

<ComponentPreview name="typography_list" />

## Inline code

<ComponentPreview name="typography_inline_code" />

## Lead

<ComponentPreview name="typography_lead" />

## Large

<ComponentPreview name="typography_large" />

## Small

<ComponentPreview name="typography_small" />

## Muted

<ComponentPreview name="typography_muted" />

## API Reference

The `Typography` component takes children and the style attributes, such as `mt_6`, `w_full` and `text_center`.

| Attribute | Type | Default |
| --- | --- | --- |
| `variant` | `TypographyVariant::H1 \| H2 \| H3 \| H4 \| P \| Blockquote \| Lead \| Large \| Small \| Muted \| InlineCode` | `P` |
