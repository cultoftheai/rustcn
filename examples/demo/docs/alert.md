---
title: Alert
description: Displays a callout for user attention.
---

<ComponentPreview name="alert_demo" padding="24" />

## Usage

```rust
use rustcn::{Alert, Button, ButtonVariant, Icon, IconName};
```

```rust
markup! {
    <Alert
        icon={Icon::new(IconName::Info)}
        title="Heads up!"
        description="You can add components and dependencies to your app using the cli."
        action=<Button variant={ButtonVariant::Outline}>"Enable"</Button>
    />
}
```

## Composition

Use the `icon`, `title`, `description` and `action` attributes to build an `Alert`.

```rust
Alert::new()
    .icon(Icon::new(IconName::Info))
    .title("Heads up!")
    .description("You can add components and dependencies to your app using the cli.")
    .action(Button::new().variant(ButtonVariant::Outline).child("Enable"))
```

## Basic

A basic alert with an icon, title and description.

<ComponentPreview name="alert_basic" padding="24" />

## Destructive

Use `variant={AlertVariant::Destructive}` to create a destructive alert.

<ComponentPreview name="alert_destructive" padding="24" />

## Action

Use `action` to add a button or other action element to the alert.

<ComponentPreview name="alert_action" padding="24" />

## Custom Colors

You can customize the alert colors with the `bg`, `border_color` and `text_color` attributes.

<ComponentPreview name="alert_colors" padding="24" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `variant` | `AlertVariant::Default \| Destructive` | `Default` |
| `icon` | `impl IntoElement` | - |
| `title` | `impl IntoElement` | - |
| `description` | `impl IntoElement` | - |
| `action` | `impl IntoElement` | - |
