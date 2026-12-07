---
title: Field
description: Combine labels, controls, and help text to compose accessible form fields and grouped inputs.
---

<ComponentPreview name="field_demo" padding="24" />

## Usage

```rust
use rustcn::{
    Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend,
    FieldOrientation, FieldSeparator, FieldSet, FieldTitle,
};
```

```rust
markup! {
    <FieldSet>
        <FieldLegend>"Profile"</FieldLegend>
        <FieldDescription>"This appears on invoices and emails."</FieldDescription>
        <FieldGroup>
            <Field>
                <FieldLabel>"Full name"</FieldLabel>
                <Input placeholder="Evil Rabbit" />
                <FieldDescription>"This appears on invoices and emails."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel>"Username"</FieldLabel>
                <Input invalid=true />
                <FieldError>"Choose another username."</FieldError>
            </Field>
            <Field orientation={FieldOrientation::Horizontal}>
                <Switch checked={self.newsletter} on_change={...} />
                <FieldLabel>"Subscribe to the newsletter"</FieldLabel>
            </Field>
        </FieldGroup>
    </FieldSet>
}
```

## Composition

A `Field` holds a single control with its label, helper text, and validation: a `FieldLabel`, a control such as `Input`, `Textarea`, `Switch` or `Select`, a `FieldDescription` and a `FieldError`.

A `FieldGroup` holds related fields in one group. Use `FieldSeparator` between sections when needed.

A `FieldSet` groups fields with a `FieldLegend` and a `FieldDescription`, usually around a `FieldGroup`.

```rust
FieldSet::new()
    .child(FieldLegend::new())
    .child(FieldDescription::new())
    .child(
        FieldGroup::new().child(
            Field::new()
                .child(FieldLabel::new())
                .child(Input::new())
                .child(FieldDescription::new())
                .child(FieldError::new()),
        ),
    )
```

## Anatomy

The `Field` family is designed for composing accessible forms. A typical field is structured as follows:

```rust
markup! {
    <Field>
        <FieldLabel>"Label"</FieldLabel>
        <Input />
        <FieldDescription>"Optional helper text."</FieldDescription>
        <FieldError>"Validation message."</FieldError>
    </Field>
}
```

- `Field` is the core wrapper for a single field.
- `FieldContent` is a flex column that groups label and description. Not required if you have no description.
- Wrap related fields with `FieldGroup`, and use `FieldSet` with `FieldLegend` for semantic grouping.

## Input

<ComponentPreview name="field_input" />

## Textarea

<ComponentPreview name="field_textarea" />

## Select

<ComponentPreview name="field_select" />

## Slider

<ComponentPreview name="field_slider" />

## Fieldset

<ComponentPreview name="field_fieldset" />

## Checkbox

<ComponentPreview name="field_checkbox" />

## Radio

<ComponentPreview name="field_radio" />

## Switch

<ComponentPreview name="field_switch" />

## Choice Card

Wrap a `Field` inside a `FieldLabel` to create a selectable card. Set `checked` on the `FieldLabel` of the selected card. This works with `RadioGroup`, `Checkbox` and `Switch` components.

<ComponentPreview name="field_choice_card" />

## Field Group

Stack `Field` components with `FieldGroup`. Add `FieldSeparator` to divide them.

<ComponentPreview name="field_group" />

## Validation and Errors

- Add the `invalid` attribute to `Field` to switch the entire block into an error state.
- Add the `invalid` attribute on the control itself to show its error style.
- Render `FieldError` immediately after the control or inside `FieldContent` to keep error messages aligned with the field.

```rust
markup! {
    <Field invalid=true>
        <FieldLabel>"Email"</FieldLabel>
        <Input invalid=true />
        <FieldError>"Enter a valid email address."</FieldError>
    </Field>
}
```

## API Reference

Every part takes the style attributes and any children.

| Attribute | Type | Default |
| --- | --- | --- |
| `Field::orientation` | `FieldOrientation::Vertical \| Horizontal` | `Vertical` |
| `Field::disabled` | `bool` | `false` |
| `Field::invalid` | `bool` | `false` |
| `FieldLegend::variant` | `FieldLegendVariant::Legend \| Label` | `Legend` |
| `FieldLabel::checked` | `bool` | `false` |
| `FieldLabel::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `FieldLabel::id` | `impl Into<ElementId>` | call site |
| `FieldSet::child` | `impl IntoElement` | - |
| `FieldLegend::child` | `impl IntoElement` | - |
| `FieldGroup::child` | `impl IntoElement` | - |
| `Field::child` | `impl IntoElement` | - |
| `FieldContent::child` | `impl IntoElement` | - |
| `FieldLabel::child` | `impl IntoElement` | - |
| `FieldTitle::child` | `impl IntoElement` | - |
| `FieldSeparator::child` | `impl IntoElement` | - |
| `FieldDescription::child` | `impl IntoElement` | - |
| `FieldError::child` | `impl IntoElement` | - |

`FieldLegend` has two variants: `Legend` and `Label`. The `Label` variant applies label sizing and alignment. Handy if you have nested `FieldSet`.
