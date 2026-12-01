---
title: Aspect Ratio
description: Displays content within a desired ratio.
---

<ComponentPreview name="aspect_ratio_demo" />

## Usage

```rust
use rustcn::{AspectRatio, cover_image};
```

```rust
markup! {
    <AspectRatio ratio={16. / 9.}>
        {img(cover_image("images/shadcn1.png", 16. / 9.))
            .absolute()
            .inset_0()
            .size_full()
            .rounded(cx.theme().radius_md)}
    </AspectRatio>
}
```

`cover_image` cuts the middle of the image to the ratio of the box, like `object-cover`. The image then fills the box and keeps its rounded corners.

## Square

A square aspect ratio component using the `ratio={1.}` attribute. This is useful for displaying images in a square format.

<ComponentPreview name="aspect_ratio_square" />

## Portrait

A portrait aspect ratio component using the `ratio={9. / 16.}` attribute. This is useful for displaying images in a portrait format.

<ComponentPreview name="aspect_ratio_portrait" />

## API Reference

The `AspectRatio` component displays content within a desired ratio.

| Attribute | Type | Default |
| --- | --- | --- |
| `ratio` | `f32` | `1.0` |
| `child` | `impl IntoElement` | - |
| `children` | `impl IntoIterator<Item = impl IntoElement>` | - |
