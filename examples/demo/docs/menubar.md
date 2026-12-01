---
title: Menubar
description: A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.
---

<ComponentPreview name="menubar_demo" />

## Usage

```rust
use rustcn::{
    Menubar, MenubarContent, MenubarGroup, MenubarItem, MenubarMenu,
    MenubarSeparator,
};
```

```rust
markup! {
    <Menubar>
        <MenubarMenu trigger="File">
            <MenubarContent>
                <MenubarGroup>
                    <MenubarItem shortcut="⌘T">"New Tab"</MenubarItem>
                    <MenubarItem>"New Window"</MenubarItem>
                </MenubarGroup>
                <MenubarSeparator />
                <MenubarGroup>
                    <MenubarItem>"Share"</MenubarItem>
                    <MenubarItem>"Print"</MenubarItem>
                </MenubarGroup>
            </MenubarContent>
        </MenubarMenu>
    </Menubar>
}
```

## Composition

A `Menubar` holds `MenubarMenu` children. A `MenubarMenu` takes the label of its trigger in the `trigger` attribute and one `MenubarContent` child. The content holds `MenubarGroup`, `MenubarLabel`, `MenubarItem`, `MenubarCheckboxItem`, `MenubarRadioGroup` with `MenubarRadioItem` children, `MenubarSeparator` and `MenubarSub`. A `MenubarSub` takes a `MenubarSubTrigger` in its `trigger` attribute and holds the entries of the submenu. The menubar keeps which menu is open itself; set `id` when you create menubars in a loop.

## Checkbox

Use `MenubarCheckboxItem` for toggleable options.

<ComponentPreview name="menubar_checkbox" />

## Radio

Use `MenubarRadioGroup` and `MenubarRadioItem` for single-select options.

<ComponentPreview name="menubar_radio" />

## Submenu

Use `MenubarSub` with a `MenubarSubTrigger` in its `trigger` attribute for nested menus.

<ComponentPreview name="menubar_submenu" />

## With Icons

<ComponentPreview name="menubar_icons" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Menubar::id` | `impl Into<ElementId>` | call site |
| `Menubar::child` | `MenubarMenu` | - |
| `Menubar::children` | `impl IntoIterator<Item = MenubarMenu>` | - |
| `MenubarMenu::trigger` | `impl IntoElement` | - |
| `MenubarMenu::child` | `MenubarContent` | - |
| `MenubarContent::side` | `MenubarSide::Top \| Right \| Bottom \| Left` | `Bottom` |
| `MenubarContent::align` | `MenubarAlign::Start \| End` | `Start` |
| `MenubarContent::side_offset` | `Pixels` | `px(8.)` |
| `MenubarContent::align_offset` | `Pixels` | `px(-4.)` |
| `MenubarContent::child` | `impl Into<MenubarEntry>` | - |
| `MenubarContent::children` | `impl IntoIterator<Item = impl Into<MenubarEntry>>` | - |
| `MenubarGroup::child` | `impl Into<MenubarEntry>` | - |
| `MenubarGroup::children` | `impl IntoIterator<Item = impl Into<MenubarEntry>>` | - |
| `MenubarLabel::inset` | `bool` | `false` |
| `MenubarItem::id` | `impl Into<ElementId>` | call site |
| `MenubarItem::variant` | `MenubarItemVariant` | `Default` |
| `MenubarItem::inset` | `bool` | `false` |
| `MenubarItem::disabled` | `bool` | `false` |
| `MenubarItem::shortcut` | `impl Into<SharedString>` | - |
| `MenubarItem::on_select` | `Fn(&mut Window, &mut App)` | - |
| `MenubarCheckboxItem::id` | `impl Into<ElementId>` | call site |
| `MenubarCheckboxItem::checked` | `bool` | `false` |
| `MenubarCheckboxItem::on_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `MenubarCheckboxItem::inset` | `bool` | `false` |
| `MenubarCheckboxItem::disabled` | `bool` | `false` |
| `MenubarRadioGroup::value` | `impl Into<SharedString>` | empty |
| `MenubarRadioGroup::on_change` | `Fn(SharedString, &mut Window, &mut App)` | - |
| `MenubarRadioGroup::child` | `MenubarRadioItem` | - |
| `MenubarRadioGroup::children` | `impl IntoIterator<Item = MenubarRadioItem>` | - |
| `MenubarRadioItem::id` | `impl Into<ElementId>` | call site |
| `MenubarRadioItem::value` | `impl Into<SharedString>` | empty |
| `MenubarRadioItem::inset` | `bool` | `false` |
| `MenubarRadioItem::disabled` | `bool` | `false` |
| `MenubarSub::trigger` | `MenubarSubTrigger` | - |
| `MenubarSub::child` | `impl Into<MenubarEntry>` | - |
| `MenubarSub::children` | `impl IntoIterator<Item = impl Into<MenubarEntry>>` | - |
| `MenubarSubTrigger::id` | `impl Into<ElementId>` | call site |
| `MenubarSubTrigger::inset` | `bool` | `false` |
| `MenubarSubTrigger::disabled` | `bool` | `false` |

`MenubarSub` accepts style attributes such as `w`; they apply to the submenu panel.

Down, Up, Enter, Space, Right, Left and Escape navigate an open menu. Right and Left move to the next and previous menu when there is no submenu to open or close.
