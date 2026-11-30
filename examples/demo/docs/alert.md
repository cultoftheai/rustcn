---
title: Alert
description: Displays a callout for user attention.
---

<ComponentPreview name="alert_demo" />

## Usage

```rust
use rustcn::Alert;
```

```rust
markup! {
    <Alert
        title="Heads up!"
        description="You can add components and dependencies to your app using the cli."
    />
}
```

## Basic

A basic alert with a title and description.

<ComponentPreview name="alert_basic" />

## Destructive

Use `variant={AlertVariant::Destructive}` to create a destructive alert.

<ComponentPreview name="alert_destructive" />

## API Reference

| Prop | Type | Default |
| --- | --- | --- |
| `variant` | `AlertVariant::Default \| Destructive` | `Default` |
| `title` | `impl IntoElement` | - |
| `description` | `impl IntoElement` | - |
