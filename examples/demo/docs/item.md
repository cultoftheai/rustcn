---
title: Item
description: A versatile component for displaying content with media, title, description, and actions.
---

<ComponentPreview name="item_demo" />

The `Item` component is a straightforward flex container that can house nearly any type of content. Use it to display a title, description, and actions. Group it with the `ItemGroup` component to create a list of items.

## Usage

```rust
use rustcn::{
    Button, Icon, IconName, Item, ItemActions, ItemContent, ItemDescription, ItemMedia,
    ItemMediaVariant, ItemTitle,
};
```

```rust
markup! {
    <Item>
        <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
        <ItemContent>
            <ItemTitle>"Title"</ItemTitle>
            <ItemDescription>"Description"</ItemDescription>
        </ItemContent>
        <ItemActions>
            <Button>"Action"</Button>
        </ItemActions>
    </Item>
}
```

## Composition

An `ItemGroup` holds `Item` and `ItemSeparator` children. An `Item` holds `ItemHeader`, `ItemMedia`, `ItemContent`, `ItemActions` and `ItemFooter` children. An `ItemContent` holds `ItemTitle` and `ItemDescription` children.

```rust
ItemGroup::new().child(
    Item::new()
        .child(ItemHeader::new())
        .child(ItemMedia::new())
        .child(
            ItemContent::new()
                .child(ItemTitle::new())
                .child(ItemDescription::new()),
        )
        .child(ItemActions::new())
        .child(ItemFooter::new()),
)
```

## Item vs Field

Use `Field` if you need to display a form input such as a checkbox, input, radio, or select.

If you only need to display content such as a title, description, and actions, use `Item`.

## Variant

Use the `variant` attribute to change the visual style of the item.

<ComponentPreview name="item_variant" />

## Size

Use the `size` attribute to change the size of the item. Available sizes are `ItemSize::Default`, `Small` and `ExtraSmall`.

<ComponentPreview name="item_size" />

## Icon

Use `ItemMedia` with `variant={ItemMediaVariant::Icon}` to display an icon.

<ComponentPreview name="item_icon" />

## Avatar

You can use `ItemMedia` with an `Avatar` or an `AvatarGroup` to display an avatar.

<ComponentPreview name="item_avatar" />

## Image

Use `ItemMedia` with `variant={ItemMediaVariant::Image}` to display an image.

<ComponentPreview name="item_image" />

## Group

Use `ItemGroup` to group related items together.

<ComponentPreview name="item_group" />

## Header

Use `ItemHeader` to add a header above the item content.

<ComponentPreview name="item_header" />

## Link

Use the `on_click` attribute to make the item clickable, like a link. The item shows a pointer and the muted background on hover.

<ComponentPreview name="item_link" />

```rust
markup! {
    <Item on_click={move |_, _, cx| cx.open_url("https://example.com/dashboard")}>
        <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::House)}</ItemMedia>
        <ItemContent>
            <ItemTitle>"Dashboard"</ItemTitle>
            <ItemDescription>"Overview of your account and activity."</ItemDescription>
        </ItemContent>
    </Item>
}
```

## Dropdown

<ComponentPreview name="item_dropdown" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Item::id` | `impl Into<ElementId>` | call site |
| `Item::variant` | `ItemVariant::Default \| Outline \| Muted` | `Default` |
| `Item::size` | `ItemSize::Default \| Small \| ExtraSmall` | `Default` |
| `Item::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `Item::child` | `ItemHeader \| ItemMedia \| ItemContent \| ItemActions \| ItemFooter` | - |
| `ItemGroup::child` | `Item \| ItemSeparator` | - |
| `ItemSeparator` | No attributes. A line between two items of a group. | - |
| `ItemMedia::variant` | `ItemMediaVariant::Default \| Icon \| Image` | `Default` |
| `ItemMedia::child` | `impl IntoElement` | - |
| `ItemContent::child` | `ItemTitle \| ItemDescription` | - |
| `ItemTitle::child` | `impl IntoElement` | - |
| `ItemDescription::child` | `impl IntoElement` | - |
| `ItemActions::child` | `impl IntoElement` | - |
| `ItemHeader::child` | `impl IntoElement` | - |
| `ItemFooter::child` | `impl IntoElement` | - |
