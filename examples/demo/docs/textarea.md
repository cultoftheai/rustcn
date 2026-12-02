---
title: Textarea
description: Displays a form textarea or a component that looks like a textarea.
---

<ComponentPreview name="textarea_demo" />

## Usage

```rust
use rustcn::Textarea;
```

```rust
markup! {
    <Textarea />
}
```

## Field

Place a label and a description above the textarea.

<ComponentPreview name="textarea_field" />

## Disabled

Use the `disabled` attribute to disable the textarea. To dim the label of a disabled field, give it `opacity={0.5}`.

<ComponentPreview name="textarea_disabled" />

## Invalid

Use the `invalid` attribute to mark the textarea as invalid. To show the label of an invalid field in red, give it `text_color={cx.theme().destructive}`.

<ComponentPreview name="textarea_invalid" />

## Button

Pair with `Button` to create a textarea with a submit button.

<ComponentPreview name="textarea_button" />

## API Reference

Without `state`, the textarea keeps its own text. Pass an `Entity<TextareaState>` created with `cx.new(TextareaState::new)` to read the text with `text()`, change it with `set_text` and listen to `TextareaEvent::Change`. Enter inserts a new line and the textarea grows with its text.

| Attribute | Type | Default |
| --- | --- | --- |
| `Textarea::id` | `impl Into<ElementId>` | call site |
| `Textarea::state` | `&Entity<TextareaState>` | its own state |
| `Textarea::placeholder` | `impl Into<SharedString>` | empty |
| `Textarea::disabled` | `bool` | `false` |
| `Textarea::invalid` | `bool` | `false` |
| `TextareaState::text` | returns `SharedString` | - |
| `TextareaState::set_text` | `impl Into<SharedString>` | - |
