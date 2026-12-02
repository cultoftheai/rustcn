---
title: Slider
description: An input where the user selects a value from within a given range.
---

<ComponentPreview name="slider_demo" />

## Usage

```rust
use rustcn::Slider;
```

```rust
markup! {
    <Slider
        value={self.value.clone()}
        max={100.}
        step={1.}
        on_change={move |value, _, cx| entity.update(cx, |this, cx| {
            this.value = value;
            cx.notify();
        })}
    />
}
```

## Range

Use two values in `value` for a range slider.

<ComponentPreview name="slider_range" />

## Multiple Thumbs

Use more values in `value` for multiple thumbs.

<ComponentPreview name="slider_multiple" />

## Vertical

Use `orientation={SliderOrientation::Vertical}` for a vertical slider.

<ComponentPreview name="slider_vertical" />

## Controlled

The slider shows `value` and reports every change with `on_change`. The view stores the new values.

<ComponentPreview name="slider_controlled" />

## Disabled

Use the `disabled` attribute to disable the slider.

<ComponentPreview name="slider_disabled" />

## API Reference

`Slider` also takes the style attributes, for example `w_full` or `h={px(160.)}`.

| Attribute | Type | Default |
| --- | --- | --- |
| `id` | `impl Into<ElementId>` | The call site |
| `value` | `impl IntoIterator<Item = f32>` | empty: thumbs at `min` and `max` |
| `min` | `f32` | `0.` |
| `max` | `f32` | `100.` |
| `step` | `f32` | `1.` |
| `orientation` | `SliderOrientation::Horizontal \| Vertical` | `Horizontal` |
| `disabled` | `bool` | `false` |
| `on_change` | `Fn(Vec<f32>, &mut Window, &mut App)` | - |
