---
title: Navigation Menu
description: A collection of links for navigating websites.
---

<ComponentPreview name="navigation_menu_demo" />

## Usage

```rust
use rustcn::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};
```

```rust
markup! {
    <NavigationMenu>
        <NavigationMenuItem trigger="Item One">
            <NavigationMenuLink>"Link"</NavigationMenuLink>
        </NavigationMenuItem>
    </NavigationMenu>
}
```

## Composition

A `NavigationMenu` holds `NavigationMenuItem` children. An item with a `trigger` shows the trigger in the menu and opens its children, usually `NavigationMenuLink`s, below it. An item without a trigger shows its children in the menu, for example a `NavigationMenuLink` with `trigger_style`. The menu keeps the open item itself: hovering a trigger opens its content, a click keeps it open.

```rust
NavigationMenu::new()
    .child(
        NavigationMenuItem::new()
            .trigger("Item One")
            .child(NavigationMenuLink::new().child("Link One"))
            .child(NavigationMenuLink::new().child("Link Two")),
    )
    .child(NavigationMenuItem::new().child(NavigationMenuLink::new().child("Link")))
```

## Link Component

Use `on_click` to navigate when a link is clicked, and `trigger_style` to style a link in the menu like a trigger.

```rust
NavigationMenuItem::new().child(
    NavigationMenuLink::new()
        .trigger_style(true)
        .on_click(|_, _, cx| cx.open_url("https://ui.shadcn.com/docs"))
        .child("Documentation"),
)
```

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `NavigationMenu::id` | `impl Into<ElementId>` | call site |
| `NavigationMenu::align` | `NavigationMenuAlign::Start \| Center \| End` | `Start` |
| `NavigationMenu::child` | `NavigationMenuItem` | - |
| `NavigationMenu::children` | `impl IntoIterator<Item = NavigationMenuItem>` | - |
| `NavigationMenuItem::trigger` | `impl IntoElement` | - |
| `NavigationMenuItem::disabled` | `bool` | `false` |
| `NavigationMenuItem::child` | `impl IntoElement` | - |
| `NavigationMenuItem::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
| `NavigationMenuLink::id` | `impl Into<ElementId>` | call site |
| `NavigationMenuLink::active` | `bool` | `false` |
| `NavigationMenuLink::trigger_style` | `bool` | `false` |
| `NavigationMenuLink::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `NavigationMenuLink::child` | `impl IntoElement` | - |
| `NavigationMenuLink::children` | `impl IntoIterator<Item = impl IntoElement>` | - |
