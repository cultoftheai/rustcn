---
title: Avatar
description: An image element with a fallback for representing the user.
---

<ComponentPreview name="avatar_demo" />

## Usage

```rust
use rustcn::Avatar;
```

```rust
markup! {
    <Avatar image="images/shadcn.jpg" fallback="CN" />
}
```

## Composition

Use the `image`, `fallback` and `badge` attributes to build an `Avatar`. An `AvatarGroup` holds `Avatar` children and an `AvatarGroupCount` in its `count` attribute.

```rust
AvatarGroup::new()
    .child(
        Avatar::new()
            .image("images/shadcn.jpg")
            .fallback("CN")
            .badge(AvatarBadge::new()),
    )
    .count(AvatarGroupCount::new().child("+3"))
```

## Basic

A basic avatar component with an image and a fallback.

<ComponentPreview name="avatar_basic" />

## Badge

Use the `AvatarBadge` component in the `badge` attribute to add a badge to the avatar. The badge is positioned at the bottom right of the avatar.

<ComponentPreview name="avatar_badge" />

Use style attributes such as `bg` on `AvatarBadge` to add custom styles to the badge such as custom colors, sizes, etc.

```rust
markup! {
    <Avatar
        image="images/shadcn.jpg"
        fallback="CN"
        badge=<AvatarBadge bg={rgb(0x00a63e)} />
    />
}
```

## Badge with Icon

You can also use the `icon` attribute of `AvatarBadge` to show an icon in the badge.

<ComponentPreview name="avatar_badge_icon" />

## Avatar Group

Use the `AvatarGroup` component to add a group of avatars.

<ComponentPreview name="avatar_group" />

## Avatar Group Count

Use `AvatarGroupCount` in the `count` attribute to add a count to the group.

<ComponentPreview name="avatar_group_count" />

## Avatar Group with Icon

You can also use the `icon` attribute of `AvatarGroupCount` to show an icon.

<ComponentPreview name="avatar_group_count_icon" />

## Sizes

Use the `size` attribute to change the size of the avatar.

<ComponentPreview name="avatar_size" />

## Dropdown

You can use the `Avatar` component as a trigger for a dropdown menu.

<ComponentPreview name="avatar_dropdown" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Avatar::size` | `AvatarSize::Small \| Default \| Large` | `Default` |
| `Avatar::image` | `impl Into<ImageSource>` | - |
| `Avatar::fallback` | `impl Into<SharedString>` | - |
| `Avatar::grayscale` | `bool` | `false` |
| `Avatar::badge` | `AvatarBadge` | - |
| `AvatarBadge::icon` | `IconName` | - |
| `AvatarGroup::grayscale` | `bool` | `false` |
| `AvatarGroup::child` | `Avatar` | - |
| `AvatarGroup::children` | `impl IntoIterator<Item = Avatar>` | - |
| `AvatarGroup::count` | `AvatarGroupCount` | - |
| `AvatarGroupCount::icon` | `IconName` | - |
| `AvatarGroupCount::child` | `impl IntoElement` | - |

Every part also takes style attributes.
