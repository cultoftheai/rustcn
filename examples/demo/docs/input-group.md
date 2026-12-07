---
title: Input Group
description: Add addons, buttons, and helper content to inputs.
---

<ComponentPreview name="input_group_demo" height="416" />

## Usage

```rust
use rustcn::{Icon, IconName, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput, InputGroupText, InputGroupTextarea};
```

```rust
markup! {
    <InputGroup>
        <InputGroupInput placeholder="Search..." />
        <InputGroupAddon>
            {Icon::new(IconName::Search)}
        </InputGroupAddon>
    </InputGroup>
}
```

## Composition

An `InputGroup` holds one `InputGroupInput` or `InputGroupTextarea` and any number of `InputGroupAddon` children. An addon holds icons, `InputGroupText`, `InputGroupButton` and other elements.

```rust
InputGroup::new()
    .child(InputGroupInput::new().placeholder("Search..."))
    .child(InputGroupAddon::new().child(Icon::new(IconName::Search)))
```

## Align

Use the `align` attribute on `InputGroupAddon` to position the addon relative to the input.

<Callout>
  The group places each addon by its `align`, wherever you add it, so the focus moves through the addons and the input in the order they are shown.
</Callout>

Use `align={InputGroupAddonAlign::InlineStart}` to position the addon at the start of the input. This is the default.

<ComponentPreview name="input_group_inline_start" height="192" />

Use `align={InputGroupAddonAlign::InlineEnd}` to position the addon at the end of the input.

<ComponentPreview name="input_group_inline_end" height="192" />

Use `align={InputGroupAddonAlign::BlockStart}` to position the addon above the input.

<ComponentPreview name="input_group_block_start" height="384" />

Use `align={InputGroupAddonAlign::BlockEnd}` to position the addon below the input.

<ComponentPreview name="input_group_block_end" height="416" />

## Icon

<ComponentPreview name="input_group_icon" height="320" />

## Text

<ComponentPreview name="input_group_text" height="320" />

## Button

<ComponentPreview name="input_group_button" />

## Kbd

<ComponentPreview name="input_group_kbd" height="160" />

## Dropdown

<ComponentPreview name="input_group_dropdown" height="224" />

## Spinner

<ComponentPreview name="input_group_spinner" height="320" />

## Textarea

<ComponentPreview name="input_group_textarea" height="384" />

## API Reference

Every part takes the style attributes.

| Attribute | Type | Default |
| --- | --- | --- |
| `InputGroup::child` | `impl Into<InputGroupChild>` | - |
| `InputGroup::children` | `impl IntoIterator<Item = impl Into<InputGroupChild>>` | - |
| `InputGroupInput::id` | `impl Into<ElementId>` | call site |
| `InputGroupInput::state` | `&Entity<InputState>` | - |
| `InputGroupInput::placeholder` | `impl Into<SharedString>` | empty |
| `InputGroupInput::input_type` | `InputType::Text \| Password` | `Text` |
| `InputGroupInput::disabled` | `bool` | `false` |
| `InputGroupInput::invalid` | `bool` | `false` |
| `InputGroupTextarea::id` | `impl Into<ElementId>` | call site |
| `InputGroupTextarea::state` | `&Entity<TextareaState>` | - |
| `InputGroupTextarea::placeholder` | `impl Into<SharedString>` | empty |
| `InputGroupTextarea::disabled` | `bool` | `false` |
| `InputGroupTextarea::invalid` | `bool` | `false` |
| `InputGroupTextarea::submit_on_enter` | `bool` | `false` |
| `InputGroupAddon::align` | `InputGroupAddonAlign` | `InlineStart` |
| `InputGroupAddon::child` | `impl IntoElement` | - |
| `InputGroupButton::id` | `impl Into<ElementId>` | call site |
| `InputGroupButton::variant` | `ButtonVariant` | `Ghost` |
| `InputGroupButton::size` | `InputGroupButtonSize` | `ExtraSmall` |
| `InputGroupButton::disabled` | `bool` | `false` |
| `InputGroupButton::expanded` | `bool` | `false` |
| `InputGroupButton::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `InputGroupButton::child` | `impl IntoElement` | - |
| `InputGroupText::child` | `impl IntoElement` | - |

`InputGroupAddonAlign` is `InlineStart`, `InlineEnd`, `BlockStart` or `BlockEnd`. `InputGroupButtonSize` is `ExtraSmall`, `Small`, `IconExtraSmall` or `IconSmall`.

Use `InlineStart` or `InlineEnd` with `InputGroupInput`, and `BlockStart` or `BlockEnd` with `InputGroupTextarea`.
