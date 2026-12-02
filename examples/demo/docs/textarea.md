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

Use `Field`, `FieldLabel`, and `FieldDescription` to create a textarea with a label and description.

<ComponentPreview name="textarea_field" />

## Disabled

Use the `disabled` attribute to disable the textarea. To style the disabled state, add the `disabled` attribute to the `Field` component.

<ComponentPreview name="textarea_disabled" />

## Invalid

Use the `invalid` attribute to mark the textarea as invalid. To style the invalid state, add the `invalid` attribute to the `Field` component.

<ComponentPreview name="textarea_invalid" />

## Button

Pair with `Button` to create a textarea with a submit button.

<ComponentPreview name="textarea_button" />

## API Reference

Without `state`, the textarea keeps its own text. Pass an `Entity<TextareaState>` created with `cx.new(TextareaState::new)` to read the text with `text()`, change it with `set_text` and listen to `TextareaEvent::Change`. Enter inserts a new line, or emits `TextareaEvent::Submit` with `submit_on_enter`; Shift+Enter always inserts a new line and the textarea grows with its text.

| Attribute | Type | Default |
| --- | --- | --- |
| `Textarea::id` | `impl Into<ElementId>` | call site |
| `Textarea::state` | `&Entity<TextareaState>` | its own state |
| `Textarea::placeholder` | `impl Into<SharedString>` | empty |
| `Textarea::disabled` | `bool` | `false` |
| `Textarea::invalid` | `bool` | `false` |
| `Textarea::submit_on_enter` | `bool` | `false` |
| `TextareaState::text` | returns `SharedString` | - |
| `TextareaState::set_text` | `impl Into<SharedString>` | - |
