---
title: Tabs
description: A set of layered sections of content—known as tab panels—that are displayed one at a time.
---

<ComponentPreview name="tabs_demo" />

## Usage

```rust
use rustcn::{Tabs, TabsContent, TabsList, TabsTrigger};
```

```rust
markup! {
    <Tabs w={px(400.)} value={self.value.clone()} on_change={...}>
        <TabsList>
            <TabsTrigger value="account">"Account"</TabsTrigger>
            <TabsTrigger value="password">"Password"</TabsTrigger>
        </TabsList>
        <TabsContent value="account">"Make changes to your account here."</TabsContent>
        <TabsContent value="password">"Change your password here."</TabsContent>
    </Tabs>
}
```

## Composition

A `Tabs` holds a `TabsList` with one `TabsTrigger` per tab, and one `TabsContent` per tab. `Tabs` shows the content whose `value` is its `value`, and reports clicks on the triggers with `on_change`.

```rust
Tabs::new()
    .value("account")
    .on_change(...)
    .child(
        TabsList::new()
            .child(TabsTrigger::new().value("account").child("Account"))
            .child(TabsTrigger::new().value("password").child("Password")),
    )
    .child(TabsContent::new().value("account").child(...))
    .child(TabsContent::new().value("password").child(...))
```

## Line

Use `variant={TabsListVariant::Line}` on `TabsList` for a line style.

<ComponentPreview name="tabs_line" />

## Vertical

Use `orientation={TabsOrientation::Vertical}` for vertical tabs.

<ComponentPreview name="tabs_vertical" />

## Disabled

<ComponentPreview name="tabs_disabled" />

## Icons

<ComponentPreview name="tabs_icons" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Tabs::id` | `impl Into<ElementId>` | call site |
| `Tabs::value` | `impl Into<SharedString>` | empty |
| `Tabs::orientation` | `TabsOrientation::Horizontal \| Vertical` | `Horizontal` |
| `Tabs::on_change` | `Fn(SharedString, &mut Window, &mut App)` | - |
| `Tabs::child` | `TabsList \| TabsContent` | - |
| `Tabs::children` | `impl IntoIterator<Item = impl Into<TabsChild>>` | - |
| `TabsList::variant` | `TabsListVariant::Default \| Line` | `Default` |
| `TabsList::child` | `TabsTrigger` | - |
| `TabsList::children` | `impl IntoIterator<Item = TabsTrigger>` | - |
| `TabsTrigger::value` | `impl Into<SharedString>` | empty |
| `TabsTrigger::disabled` | `bool` | `false` |
| `TabsTrigger::child` | `impl IntoElement` | - |
| `TabsContent::value` | `impl Into<SharedString>` | empty |
| `TabsContent::child` | `impl IntoElement` | - |
