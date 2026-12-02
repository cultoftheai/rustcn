---
title: Carousel
description: A carousel with motion and swipe.
---

<ComponentPreview name="carousel_demo" />

## Usage

```rust
use rustcn::{Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious};
```

```rust
markup! {
    <Carousel
        index={self.index}
        on_change={move |index, _, cx| entity.update(cx, |this, cx| {
            this.index = index;
            cx.notify();
        })}
    >
        <CarouselContent>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
        </CarouselContent>
        <CarouselPrevious />
        <CarouselNext />
    </Carousel>
}
```

## Composition

A `Carousel` holds one `CarouselContent` with `CarouselItem` children, and a `CarouselPrevious` and a `CarouselNext`. The carousel shows the slide of `index` and reports changes with `on_change`.

```rust
Carousel::new()
    .index(0)
    .on_change(...)
    .child(
        CarouselContent::new()
            .child(CarouselItem::new().child(...))
            .child(CarouselItem::new().child(...)),
    )
    .child(CarouselPrevious::new())
    .child(CarouselNext::new())
```

## Sizes

To set the size of the items, use the `basis` attribute on the `CarouselItem`. It is a share of the carousel: `1.` is the full width.

<ComponentPreview name="carousel_size" />

```rust
// 33% of the carousel width.
markup! {
    <Carousel>
        <CarouselContent>
            <CarouselItem basis={1. / 3.}>"..."</CarouselItem>
            <CarouselItem basis={1. / 3.}>"..."</CarouselItem>
            <CarouselItem basis={1. / 3.}>"..."</CarouselItem>
        </CarouselContent>
    </Carousel>
}
```

## Spacing

To set the spacing between the items, use the `spacing` attribute on the `CarouselContent`. It sets the padding before each item and the negative margin of the content. The default is `px(16.)`.

<ComponentPreview name="carousel_spacing" />

```rust
markup! {
    <Carousel>
        <CarouselContent spacing={px(16.)}>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
        </CarouselContent>
    </Carousel>
}
```

## Orientation

Use the `orientation` attribute to set the orientation of the carousel. A vertical carousel needs a height on its `CarouselContent`.

<ComponentPreview name="carousel_orientation" />

```rust
markup! {
    <Carousel orientation={CarouselOrientation::Vertical}>
        <CarouselContent h={px(270.)}>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
        </CarouselContent>
    </Carousel>
}
```

## Options

Use the `align` attribute to align the snapped slide with the start or the center of the carousel. The default is `CarouselAlign::Center`.

```rust
markup! {
    <Carousel align={CarouselAlign::Start}>
        <CarouselContent>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
        </CarouselContent>
    </Carousel>
}
```

## API

Use the `index` and `on_change` attributes to control the carousel. Keep the index in your view: it tells which slide is shown.

<ComponentPreview name="carousel_api" />

## Events

The carousel calls `on_change` with the new index when the user clicks a button, presses an arrow key or drags the slides.

```rust
markup! {
    <Carousel
        index={self.index}
        on_change={move |index, _, cx| entity.update(cx, |this, cx| {
            this.index = index;
            cx.notify();
        })}
    >
        <CarouselContent>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
            <CarouselItem>"..."</CarouselItem>
        </CarouselContent>
    </Carousel>
}
```

## Plugins

rustcn has no plugins. To play the slides automatically, advance the index from a timer in your view. This example moves to the next slide every 2 seconds, pauses while the pointer is over the carousel and stops when the user changes the slide.

<ComponentPreview name="carousel_plugin" />

## API Reference

`Carousel`, `CarouselContent`, `CarouselItem`, `CarouselPrevious` and `CarouselNext` also take the style attributes, for example `w_full` or `max_w={px(320.)}`.

| Attribute | Type | Default |
| --- | --- | --- |
| `Carousel::id` | `impl Into<ElementId>` | call site |
| `Carousel::index` | `usize` | `0` |
| `Carousel::orientation` | `CarouselOrientation::Horizontal \| Vertical` | `Horizontal` |
| `Carousel::align` | `CarouselAlign::Start \| Center` | `Center` |
| `Carousel::on_change` | `Fn(usize, &mut Window, &mut App)` | - |
| `Carousel::child` | `CarouselContent \| CarouselPrevious \| CarouselNext` | - |
| `CarouselContent::spacing` | `Pixels` | `px(16.)` |
| `CarouselContent::child` | `CarouselItem` | - |
| `CarouselItem::basis` | `f32` | `1.` |
| `CarouselItem::child` | `impl IntoElement` | - |
| `CarouselPrevious::variant` | `ButtonVariant` | `Outline` |
| `CarouselPrevious::size` | `ButtonSize` | `IconSmall` |
| `CarouselNext::variant` | `ButtonVariant` | `Outline` |
| `CarouselNext::size` | `ButtonSize` | `IconSmall` |
