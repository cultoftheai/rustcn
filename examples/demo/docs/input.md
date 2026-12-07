---
title: Input
description: A text input component for forms and user data entry with built-in styling and accessibility features.
---

<ComponentPreview name="input_demo" />

## Usage

```rust
use rustcn::{Input, InputState};
```

```rust
markup! {
    <Input state={&self.name} placeholder="Name" />
}
```

## Basic

<ComponentPreview name="input_basic" />

## Field

Place a label above the input and a description below it.

<ComponentPreview name="input_field" />

## Field Group

Stack several fields in a column to build forms.

<ComponentPreview name="input_fieldgroup" />

## Disabled

Use the `disabled` attribute to disable the input. To dim the label of a disabled field, give it `opacity={0.5}`.

<ComponentPreview name="input_disabled" />

## Invalid

Use the `invalid` attribute to mark the input as invalid. To show the label of an invalid field in red, give it `text_color={cx.theme().destructive}`.

<ComponentPreview name="input_invalid" />

## File

Use `input_type={InputType::File}` to create a file input. A click opens the file dialog of the system, and `InputState::paths` returns the chosen file.

<ComponentPreview name="input_file" />

## Inline

Place an `Input` and a `Button` in a row to create a search input with a button.

<ComponentPreview name="input_inline" />

## Grid

Use a row of equal columns to place multiple inputs side by side.

<ComponentPreview name="input_grid" padding="24" />

## Required

Add a red asterisk to the label to indicate required inputs.

<ComponentPreview name="input_required" />

## Badge

Use `Badge` in the label to highlight a recommended field.

<ComponentPreview name="input_badge" />

## Input Group

To add icons, text, or buttons inside an input, use the `InputGroup` component. See the Input Group component for more examples.

<ComponentPreview name="input_input_group" />

## Button Group

To add buttons to an input, use the `ButtonGroup` component. See the Button Group page for more examples.

<ComponentPreview name="input_button_group" />

## Form

A full form example with multiple inputs, a select, and a button.

<ComponentPreview name="input_form" />

## API Reference

Without `state`, the input keeps its own text. Pass an `Entity<InputState>` created with `cx.new(InputState::new)` to read the text with `text()`, change it with `set_text` and listen to `InputEvent::Change`. A file input emits `InputEvent::Change` when the user chooses a file.

| Attribute | Type | Default |
| --- | --- | --- |
| `Input::id` | `impl Into<ElementId>` | call site |
| `Input::state` | `&Entity<InputState>` | its own state |
| `Input::placeholder` | `impl Into<SharedString>` | empty |
| `Input::input_type` | `InputType::Text \| Password \| File` | `Text` |
| `Input::disabled` | `bool` | `false` |
| `Input::invalid` | `bool` | `false` |
| `InputState::text` | returns `SharedString` | - |
| `InputState::set_text` | `impl Into<SharedString>` | - |
| `InputState::paths` | returns `&[PathBuf]` | - |
