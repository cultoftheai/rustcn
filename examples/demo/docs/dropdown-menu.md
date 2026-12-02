---
title: Dropdown Menu
description: Displays a menu to the user — such as a set of actions or functions — triggered by a button.
---

<ComponentPreview name="dropdown_menu_demo" />

## Usage

```rust
use rustcn::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator,
};
```

```rust
markup! {
    <DropdownMenu
        open={self.open}
        on_open_change={...}
        trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open"</Button>
    >
        <DropdownMenuContent>
            <DropdownMenuGroup>
                <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                <DropdownMenuItem>"Profile"</DropdownMenuItem>
                <DropdownMenuItem>"Billing"</DropdownMenuItem>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
                <DropdownMenuItem>"Team"</DropdownMenuItem>
                <DropdownMenuItem>"Subscription"</DropdownMenuItem>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
}
```

## Composition

A `DropdownMenu` takes its button in the `trigger` attribute and one `DropdownMenuContent` child. The content holds `DropdownMenuGroup`, `DropdownMenuLabel`, `DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuRadioGroup` with `DropdownMenuRadioItem` children, `DropdownMenuSeparator` and `DropdownMenuSub`. A `DropdownMenuSub` takes a `DropdownMenuSubTrigger` in its `trigger` attribute and holds the entries of the submenu. The menu is controlled: keep `open` in your view, set it in `on_open_change`, and pass it to `expanded` of the trigger button.

## Basic

A basic dropdown menu with labels and separators.

<ComponentPreview name="dropdown_menu_basic" />

## Submenu

Use `DropdownMenuSub` to nest secondary actions.

<ComponentPreview name="dropdown_menu_submenu" />

## Shortcuts

Use the `shortcut` attribute of `DropdownMenuItem` to show keyboard hints.

<ComponentPreview name="dropdown_menu_shortcuts" />

## Icons

Combine icons with labels for quick scanning.

<ComponentPreview name="dropdown_menu_icons" />

## Checkboxes

Use `DropdownMenuCheckboxItem` for toggles.

<ComponentPreview name="dropdown_menu_checkboxes" />

## Checkboxes Icons

Add icons to checkbox items.

<ComponentPreview name="dropdown_menu_checkboxes_icons" />

## Radio Group

Use `DropdownMenuRadioGroup` for exclusive choices.

<ComponentPreview name="dropdown_menu_radio_group" />

## Radio Icons

Show radio options with icons.

<ComponentPreview name="dropdown_menu_radio_icons" />

## Destructive

Use `variant={DropdownMenuItemVariant::Destructive}` for irreversible actions.

<ComponentPreview name="dropdown_menu_destructive" />

## Avatar

An account switcher dropdown triggered by an avatar.

<ComponentPreview name="dropdown_menu_avatar" />

## Complex

A richer example combining groups, icons, and submenus.

<ComponentPreview name="dropdown_menu_complex" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `DropdownMenu::id` | `impl Into<ElementId>` | call site |
| `DropdownMenu::open` | `bool` | `false` |
| `DropdownMenu::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `DropdownMenu::trigger` | `impl IntoElement` | - |
| `DropdownMenu::child` | `DropdownMenuContent` | - |
| `DropdownMenuContent::side` | `DropdownMenuSide::Top \| Right \| Bottom \| Left` | `Bottom` |
| `DropdownMenuContent::align` | `DropdownMenuAlign::Start \| End` | `Start` |
| `DropdownMenuContent::side_offset` | `Pixels` | `px(4.)` |
| `DropdownMenuContent::align_offset` | `Pixels` | `px(0.)` |
| `DropdownMenuContent::child` | `impl Into<DropdownMenuEntry>` | - |
| `DropdownMenuContent::children` | `impl IntoIterator<Item = impl Into<DropdownMenuEntry>>` | - |
| `DropdownMenuGroup::child` | `impl Into<DropdownMenuEntry>` | - |
| `DropdownMenuGroup::children` | `impl IntoIterator<Item = impl Into<DropdownMenuEntry>>` | - |
| `DropdownMenuLabel::inset` | `bool` | `false` |
| `DropdownMenuItem::id` | `impl Into<ElementId>` | call site |
| `DropdownMenuItem::variant` | `DropdownMenuItemVariant` | `Default` |
| `DropdownMenuItem::inset` | `bool` | `false` |
| `DropdownMenuItem::disabled` | `bool` | `false` |
| `DropdownMenuItem::shortcut` | `impl Into<SharedString>` | - |
| `DropdownMenuItem::on_select` | `Fn(&mut Window, &mut App)` | - |
| `DropdownMenuCheckboxItem::id` | `impl Into<ElementId>` | call site |
| `DropdownMenuCheckboxItem::checked` | `bool` | `false` |
| `DropdownMenuCheckboxItem::on_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `DropdownMenuCheckboxItem::inset` | `bool` | `false` |
| `DropdownMenuCheckboxItem::disabled` | `bool` | `false` |
| `DropdownMenuRadioGroup::value` | `impl Into<SharedString>` | empty |
| `DropdownMenuRadioGroup::on_change` | `Fn(SharedString, &mut Window, &mut App)` | - |
| `DropdownMenuRadioGroup::child` | `DropdownMenuRadioItem` | - |
| `DropdownMenuRadioGroup::children` | `impl IntoIterator<Item = DropdownMenuRadioItem>` | - |
| `DropdownMenuRadioItem::id` | `impl Into<ElementId>` | call site |
| `DropdownMenuRadioItem::value` | `impl Into<SharedString>` | empty |
| `DropdownMenuRadioItem::inset` | `bool` | `false` |
| `DropdownMenuRadioItem::disabled` | `bool` | `false` |
| `DropdownMenuRadioItem::close_on_click` | `bool` | `false` |
| `DropdownMenuSub::trigger` | `DropdownMenuSubTrigger` | - |
| `DropdownMenuSub::child` | `impl Into<DropdownMenuEntry>` | - |
| `DropdownMenuSub::children` | `impl IntoIterator<Item = impl Into<DropdownMenuEntry>>` | - |
| `DropdownMenuSubTrigger::id` | `impl Into<ElementId>` | call site |
| `DropdownMenuSubTrigger::inset` | `bool` | `false` |
| `DropdownMenuSubTrigger::disabled` | `bool` | `false` |
| `Button::expanded` | `bool` | `false` |

Down, Up, Enter, Space, Right, Left and Escape navigate an open menu.
