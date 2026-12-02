---
title: Progress
description: Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.
---

<ComponentPreview name="progress_demo" />

## Usage

```rust
use rustcn::Progress;
```

```rust
markup! { <Progress value={33.} /> }
```

## Composition

Use the `label` and `show_value` attributes to add a label and value display. The progress renders its track and indicator itself.

```rust
markup! {
    <Progress value={56.} label="Upload progress" show_value=true w_full max_w={px(384.)} />
}
```

## Label

Use the `label` and `show_value` attributes to add a label and value display.

<ComponentPreview name="progress_label" />

## Controlled

A progress bar that can be controlled by a slider.

<ComponentPreview name="progress_controlled" />

## API Reference

`Progress` also takes the style attributes, for example `w_full` or `max_w={px(384.)}`.

| Attribute | Type | Default |
| --- | --- | --- |
| `value` | `f32` from `0.` to `100.` | `0.` |
| `label` | `impl IntoElement` | - |
| `show_value` | `bool` | `false` |
