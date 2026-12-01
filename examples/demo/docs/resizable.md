---
title: Resizable
description: Accessible resizable panel groups and layouts.
---

<ComponentPreview name="resizable_demo" />

## Usage

```rust
use rustcn::{ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup};
```

```rust
markup! {
    <ResizablePanelGroup orientation={ResizableOrientation::Horizontal}>
        <ResizablePanel>"One"</ResizablePanel>
        <ResizableHandle />
        <ResizablePanel>"Two"</ResizablePanel>
    </ResizablePanelGroup>
}
```

## Composition

Use the following composition to build a `ResizablePanelGroup`:

```rust
ResizablePanelGroup::new()
    .child(ResizablePanel::new().child("One"))
    .child(ResizableHandle::new())
    .child(ResizablePanel::new().child("Two"))
```

## Vertical

Use `orientation={ResizableOrientation::Vertical}` for vertical resizing.

<ComponentPreview name="resizable_vertical" />

## Handle

Use the `with_handle` attribute on `ResizableHandle` to show a visible handle.

<ComponentPreview name="resizable_handle" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `ResizablePanelGroup::id` | `impl Into<ElementId>` | call site |
| `ResizablePanelGroup::orientation` | `ResizableOrientation` | `Horizontal` |
| `ResizablePanelGroup::child` | `impl Into<ResizableChild>` | - |
| `ResizablePanelGroup::children` | `impl IntoIterator<Item = impl Into<ResizableChild>>` | - |
| `ResizablePanel::default_size` | `f32` (percent) | equal share |
| `ResizablePanel::child` | `impl IntoElement` | - |
| `ResizablePanel::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `ResizableHandle::with_handle` | `bool` | `false` |
