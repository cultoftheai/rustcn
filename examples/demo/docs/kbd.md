---
title: Kbd
description: Used to display textual user input from keyboard.
---

<ComponentPreview name="kbd_demo" />

## Usage

```rust
use rustcn::Kbd;
```

```rust
markup! {
    <Kbd>"Ctrl"</Kbd>
}
```

## Composition

Use the following composition to build `Kbd` and `KbdGroup`.

```rust
KbdGroup::new()
    .child(Kbd::new().child("Ctrl"))
    .child(Kbd::new().child("B"))
```

## Group

Use the `KbdGroup` component to group keyboard keys together.

<ComponentPreview name="kbd_group" />

## Button

Use the `Kbd` component inside a `Button` component to display a keyboard key inside a button.

<ComponentPreview name="kbd_button" />

## Tooltip

You can use the `Kbd` component inside a `Tooltip` component to display a tooltip with a keyboard key. Set `in_tooltip` on each `Kbd` and `has_kbd` on the `Tooltip`.

<ComponentPreview name="kbd_tooltip" />

## Input Group

You can use the `Kbd` component inside a `InputGroupAddon` component to display a keyboard key inside an input group.

<ComponentPreview name="kbd_input_group" />

## API Reference

Use the `Kbd` component to display a keyboard key.

| Attribute | Type | Default |
| --- | --- | --- |
| `in_tooltip` | `bool` | `false` |

The children are the content of the key, and the style attributes style the key.

Use the `KbdGroup` component to group `Kbd` components together. It has no attributes: its children are the keys, and the style attributes style the group.
