---
title: Card
description: Displays a card with header, content, and footer.
---

<ComponentPreview name="card_demo" />

## Usage

```rust
use rustcn::{Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
```

```rust
markup! {
    <Card>
        <CardHeader>
            <CardTitle>"Card Title"</CardTitle>
            <CardDescription>"Card Description"</CardDescription>
            <CardAction>"Card Action"</CardAction>
        </CardHeader>
        <CardContent>"Card Content"</CardContent>
        <CardFooter>"Card Footer"</CardFooter>
    </Card>
}
```

## Composition

Use the following composition to build a `Card`. A `Card` holds `CardHeader`, `CardContent` and `CardFooter` children, and any other element, such as an image. A `CardHeader` holds `CardTitle`, `CardDescription` and `CardAction` children.

```rust
Card::new()
    .child(
        CardHeader::new()
            .child(CardTitle::new())
            .child(CardDescription::new())
            .child(CardAction::new()),
    )
    .child(CardContent::new())
    .child(CardFooter::new())
```

## Size

Use `size={CardSize::Small}` to set the size of the card to small. The small size variant uses smaller spacing.

<ComponentPreview name="card_small" />

## Spacing

In addition to the `size` attribute, you can use the `spacing` attribute to control the spacing between sections and the inset of card parts.

```rust
markup! {
    <Card spacing={px(24.)}>...</Card>
}
```

<ComponentPreview name="card_spacing" />

Use negative margins equal to the spacing, such as `mx={px(-16.)}` for a default card, to make content go edge to edge while keeping it aligned with the card inset. When the edge-to-edge content sits above a footer, use `mb={px(-16.)}` on `CardContent` to remove the section gap.

<ComponentPreview name="card_edge_to_edge" />

## Image

Add an image before the card header to create a card with an image. Set `pt_0` on the card and round the top corners of the image with `rounded_t`.

<ComponentPreview name="card_image" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Card::size` | `CardSize::Default \| Small` | `Default` |
| `Card::spacing` | `Pixels` | 16px or 12px from `size` |
| `Card::child` | `CardHeader \| CardContent \| CardFooter \| impl IntoElement` | - |
| `CardHeader::child` | `CardTitle \| CardDescription \| CardAction` | - |
| `CardTitle::child` | `impl IntoElement` | - |
| `CardDescription::child` | `impl IntoElement` | - |
| `CardAction::child` | `impl IntoElement` | - |
| `CardContent::child` | `impl IntoElement` | - |
| `CardFooter::child` | `impl IntoElement` | - |
