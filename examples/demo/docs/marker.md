---
title: Marker
description: Displays an inline status, system note, bordered row, or labeled separator in a conversation.
---

<ComponentPreview name="marker_demo" compact theme="blue" />

The `Marker` component displays inline conversation markers such as status updates, system notes, bordered rows, and labeled separators. Compose it with `Message` in a conversation thread.

## Usage

```rust
use rustcn::{Icon, IconName, Marker};
```

```rust
markup! {
    <Marker icon={Icon::new(IconName::Check)}>"Explored 4 files"</Marker>
}
```

## Composition

A `Marker` takes its icon in the `icon` attribute and its content as children. The icon comes first, then the content.

```rust
Marker::new()
    .icon(Icon::new(IconName::Check))
    .child("Explored 4 files")
```

## Features

- Inline marker, bordered row, and labeled separator variants
- An icon slot in front of the content
- Clickable markers with `on_click`, and link markers with `link`
- Pairs with `Shimmer` for streaming status text
- Custom styles through the `Styled` attributes of the marker

## Variants

Use `variant` to switch between an inline marker, bordered row, and labeled separator.

<ComponentPreview name="marker_variants" compact theme="blue" />

| Variant | Description |
| --- | --- |
| `MarkerVariant::Default` | An inline marker for status, notes, and actions. |
| `MarkerVariant::Border` | A default marker with a bottom border under the row. |
| `MarkerVariant::Separator` | A centered label with divider lines on each side. |

## Status

Put a `Spinner` in the `icon` attribute for streaming or in-progress markers.

<ComponentPreview name="marker_status" compact theme="blue" />

## Shimmer

Put a `Shimmer` in the marker for an animated streaming-text effect. A highlight derived from the text color sweeps across the text every 2 seconds.

<ComponentPreview name="marker_shimmer" compact theme="blue" />

```rust
markup! {
    <Marker>{Shimmer::new("Thinking...")}</Marker>
}
```

## Separator

Use the `Separator` variant for labeled dividers, such as dates or section breaks, in a conversation. A Checkpoint is a separator with a button that restores the thread to that point.

<ComponentPreview name="marker_separator" compact theme="blue" />

## Border

Use the `Border` variant for status rows that should keep the default marker alignment while separating the next row.

<ComponentPreview name="marker_border" compact theme="blue" />

## With Icon

Use the `icon` attribute to render an icon alongside the content. Use `flex_col` to stack the icon above the content.

<ComponentPreview name="marker_icon" compact theme="blue" />

## Links and Buttons

Use the `on_click` attribute to make a marker clickable, and `link=true` to underline it like a link.

<ComponentPreview name="marker_link_button" compact theme="blue" />

```rust
markup! {
    <Marker link=true>"View the pull request"</Marker>
}
```

## API Reference

The `Marker` component also takes the `Styled` attributes, for example `flex_col`.

| Attribute | Type | Default |
| --- | --- | --- |
| `variant` | `MarkerVariant::Default \| Border \| Separator` | `Default` |
| `icon` | `impl IntoElement` | - |
| `link` | `bool` | `false` |
| `on_click` | `impl Fn(&ClickEvent, &mut Window, &mut App) + 'static` | - |
| `id` | `impl Into<ElementId>` | The call site |
| `child` | `impl IntoElement` | - |
