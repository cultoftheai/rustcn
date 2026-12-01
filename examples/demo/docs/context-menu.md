---
title: Context Menu
description: Displays a menu of actions triggered by a right click.
---

<ComponentPreview name="context_menu_demo" />

## Usage

```rust
use rustcn::{ContextMenu, ContextMenuContent, ContextMenuItem};
```

```rust
markup! {
    <ContextMenu
        open={self.open}
        on_open_change={...}
        trigger=<div>"Right click here"</div>
    >
        <ContextMenuContent>
            <ContextMenuItem>"Profile"</ContextMenuItem>
            <ContextMenuItem>"Billing"</ContextMenuItem>
            <ContextMenuItem>"Team"</ContextMenuItem>
            <ContextMenuItem>"Subscription"</ContextMenuItem>
        </ContextMenuContent>
    </ContextMenu>
}
```

## Composition

A `ContextMenu` takes the area that opens it in the `trigger` attribute and one `ContextMenuContent` child. The content holds `ContextMenuGroup`, `ContextMenuLabel`, `ContextMenuItem`, `ContextMenuCheckboxItem`, `ContextMenuRadioGroup` with `ContextMenuRadioItem` children, `ContextMenuSeparator` and `ContextMenuSub`. A `ContextMenuSub` takes a `ContextMenuSubTrigger` in its `trigger` attribute and holds the entries of the submenu. The menu is controlled: keep `open` in your view and set it in `on_open_change`.

## Basic

A simple context menu with a few actions.

<ComponentPreview name="context_menu_basic" />

## Submenu

Use `ContextMenuSub` to nest secondary actions.

<ComponentPreview name="context_menu_submenu" />

## Shortcuts

Use the `shortcut` attribute of `ContextMenuItem` to show keyboard hints.

<ComponentPreview name="context_menu_shortcuts" />

## Groups

Group related actions and separate them with dividers.

<ComponentPreview name="context_menu_groups" />

## Icons

Combine icons with labels for quick scanning.

<ComponentPreview name="context_menu_icons" />

## Checkboxes

Use `ContextMenuCheckboxItem` for toggles.

<ComponentPreview name="context_menu_checkboxes" />

## Radio

Use `ContextMenuRadioItem` for exclusive choices.

<ComponentPreview name="context_menu_radio" />

## Destructive

Use `variant={ContextMenuItemVariant::Destructive}` to style the menu item as destructive.

<ComponentPreview name="context_menu_destructive" />

## Sides

Control the menu placement with the `side` and `align` attributes of `ContextMenuContent`.

<ComponentPreview name="context_menu_sides" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `ContextMenu::id` | `impl Into<ElementId>` | call site |
| `ContextMenu::open` | `bool` | `false` |
| `ContextMenu::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `ContextMenu::trigger` | `impl IntoElement` | - |
| `ContextMenu::child` | `ContextMenuContent` | - |
| `ContextMenuContent::side` | `ContextMenuSide::Top \| Right \| Bottom \| Left` | `Right` |
| `ContextMenuContent::align` | `ContextMenuAlign::Start \| End` | `Start` |
| `ContextMenuContent::side_offset` | `Pixels` | `px(0.)` |
| `ContextMenuContent::align_offset` | `Pixels` | `px(4.)` |
| `ContextMenuContent::child` | `impl Into<ContextMenuEntry>` | - |
| `ContextMenuContent::children` | `impl IntoIterator<Item = impl Into<ContextMenuEntry>>` | - |
| `ContextMenuGroup::child` | `impl Into<ContextMenuEntry>` | - |
| `ContextMenuGroup::children` | `impl IntoIterator<Item = impl Into<ContextMenuEntry>>` | - |
| `ContextMenuLabel::inset` | `bool` | `false` |
| `ContextMenuItem::id` | `impl Into<ElementId>` | call site |
| `ContextMenuItem::variant` | `ContextMenuItemVariant` | `Default` |
| `ContextMenuItem::inset` | `bool` | `false` |
| `ContextMenuItem::disabled` | `bool` | `false` |
| `ContextMenuItem::shortcut` | `impl Into<SharedString>` | - |
| `ContextMenuItem::on_select` | `Fn(&mut Window, &mut App)` | - |
| `ContextMenuCheckboxItem::id` | `impl Into<ElementId>` | call site |
| `ContextMenuCheckboxItem::checked` | `bool` | `false` |
| `ContextMenuCheckboxItem::on_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `ContextMenuCheckboxItem::inset` | `bool` | `false` |
| `ContextMenuCheckboxItem::disabled` | `bool` | `false` |
| `ContextMenuRadioGroup::value` | `impl Into<SharedString>` | empty |
| `ContextMenuRadioGroup::on_change` | `Fn(SharedString, &mut Window, &mut App)` | - |
| `ContextMenuRadioGroup::child` | `ContextMenuRadioItem` | - |
| `ContextMenuRadioGroup::children` | `impl IntoIterator<Item = ContextMenuRadioItem>` | - |
| `ContextMenuRadioItem::id` | `impl Into<ElementId>` | call site |
| `ContextMenuRadioItem::value` | `impl Into<SharedString>` | empty |
| `ContextMenuRadioItem::inset` | `bool` | `false` |
| `ContextMenuRadioItem::disabled` | `bool` | `false` |
| `ContextMenuSub::trigger` | `ContextMenuSubTrigger` | - |
| `ContextMenuSub::child` | `impl Into<ContextMenuEntry>` | - |
| `ContextMenuSub::children` | `impl IntoIterator<Item = impl Into<ContextMenuEntry>>` | - |
| `ContextMenuSubTrigger::id` | `impl Into<ElementId>` | call site |
| `ContextMenuSubTrigger::inset` | `bool` | `false` |
| `ContextMenuSubTrigger::disabled` | `bool` | `false` |

`ContextMenuSub` accepts style attributes such as `w`; they apply to the submenu panel.

Down, Up, Enter, Space, Right, Left and Escape navigate an open menu.
