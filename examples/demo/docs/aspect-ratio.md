---
title: Aspect Ratio
description: Displays content within a desired ratio.
---

<ComponentPreview name="aspect_ratio_demo" />

## Usage

```rust
use rustcn::AspectRatio;
```

```rust
markup! {
    <AspectRatio ratio={16. / 9.} overflow_hidden>
        {img("images/shadcn1.png")
            .absolute()
            .inset_0()
            .size_full()
            .rounded(cx.theme().radius_md)
            .object_fit(ObjectFit::Cover)}
    </AspectRatio>
}
```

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
