---
title: Command
description: Command menu for search and quick actions.
---

<ComponentPreview name="command_demo" />

## Usage

```rust
use rustcn::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator,
};
```

```rust
markup! {
    <Command max_w={px(384.)} border_1 border_color={cx.theme().border}>
        <CommandInput placeholder="Type a command or search..." />
        <CommandList>
            <CommandEmpty>"No results found."</CommandEmpty>
            <CommandGroup heading="Suggestions">
                <CommandItem>"Calendar"</CommandItem>
                <CommandItem>"Search Emoji"</CommandItem>
                <CommandItem>"Calculator"</CommandItem>
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Settings">
                <CommandItem>"Profile"</CommandItem>
                <CommandItem>"Billing"</CommandItem>
                <CommandItem>"Settings"</CommandItem>
            </CommandGroup>
        </CommandList>
    </Command>
}
```

## Composition

A `Command` holds a `CommandInput` and a `CommandList`. The list holds `CommandEmpty`, `CommandGroup` and `CommandSeparator` children, and each group holds `CommandItem` children. An item takes icons and texts as children; its texts are what the input filters. Use the `shortcut` attribute of an item for a keyboard hint and `on_select` for its action. Wrap the `Command` in a `CommandDialog` to show it in a modal.

## Basic

A simple command menu in a dialog.

<ComponentPreview name="command_basic" />

## Shortcuts

Use the `shortcut` attribute of `CommandItem` to show keyboard hints.

<ComponentPreview name="command_shortcuts" />

## Groups

A command menu with groups, icons and separators.

<ComponentPreview name="command_groups" />

## Scrollable

Scrollable command menu with multiple items.

<ComponentPreview name="command_scrollable" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Command::id` | `impl Into<ElementId>` | call site |
| `Command::child` | `impl Into<CommandChild>` | - |
| `Command::children` | `impl IntoIterator<Item = impl Into<CommandChild>>` | - |
| `CommandDialog::id` | `impl Into<ElementId>` | call site |
| `CommandDialog::open` | `bool` | `false` |
| `CommandDialog::on_close` | `Fn(&mut Window, &mut App)` | - |
| `CommandDialog::child` | `Command` | - |
| `CommandInput::placeholder` | `impl Into<SharedString>` | empty |
| `CommandList::child` | `impl Into<CommandEntry>` | - |
| `CommandList::children` | `impl IntoIterator<Item = impl Into<CommandEntry>>` | - |
| `CommandEmpty::child` | `impl IntoElement` | - |
| `CommandGroup::heading` | `impl Into<SharedString>` | - |
| `CommandGroup::child` | `CommandItem` | - |
| `CommandGroup::children` | `impl IntoIterator<Item = CommandItem>` | - |
| `CommandItem::id` | `impl Into<ElementId>` | call site |
| `CommandItem::disabled` | `bool` | `false` |
| `CommandItem::shortcut` | `impl Into<SharedString>` | - |
| `CommandItem::on_select` | `Fn(&mut Window, &mut App)` | - |
| `CommandItem::child` | `impl Into<CommandItemChild>` (a text or an `Icon`) | - |

Down, Up and Enter navigate the list while the input has focus. Escape closes a `CommandDialog`.
