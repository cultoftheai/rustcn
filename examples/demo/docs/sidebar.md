---
title: Sidebar
description: A composable, themeable and customizable sidebar component.
---

<ComponentPreview name="sidebar_demo" height="400" padding="0" />

A sidebar that collapses to icons.

Sidebars are one of the most complex components to build. They are central to any application and often contain a lot of moving parts.

We now have a solid foundation to build on top of. Composable. Themeable. Customizable.

## Usage

```rust
use rustcn::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarInset,
    SidebarProvider, SidebarTrigger,
};
```

```rust
markup! {
    <SidebarProvider
        open={self.open}
        on_open_change={...}
        sidebar=<Sidebar>
            <SidebarHeader />
            <SidebarContent>
                <SidebarGroup />
                <SidebarGroup />
            </SidebarContent>
            <SidebarFooter />
        </Sidebar>
    >
        <SidebarInset>
            <SidebarTrigger />
        </SidebarInset>
    </SidebarProvider>
}
```

## Composition

Use the following composition to build a `Sidebar` layout:

```rust
SidebarProvider::new()
    .sidebar(
        Sidebar::new()
            .child(SidebarHeader::new())
            .child(
                SidebarContent::new()
                    .child(
                        SidebarGroup::new()
                            .action(SidebarGroupAction::new())
                            .child(SidebarGroupLabel::new())
                            .child(SidebarGroupContent::new())
                            .child(
                                SidebarMenu::new()
                                    .child(
                                        SidebarMenuItem::new()
                                            .action(SidebarMenuAction::new())
                                            .child(SidebarMenuButton::new())
                                            .child(SidebarMenuBadge::new()),
                                    )
                                    .child(
                                        SidebarMenuItem::new()
                                            .child(SidebarMenuButton::new())
                                            .child(
                                                SidebarMenuSub::new()
                                                    .child(SidebarMenuSubItem::new())
                                                    .child(SidebarMenuSubItem::new()),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        SidebarGroup::new().child(
                            SidebarMenu::new()
                                .child(SidebarMenuItem::new())
                                .child(SidebarMenuItem::new()),
                        ),
                    ),
            )
            .child(SidebarFooter::new())
            .child(SidebarRail::new()),
    )
    .child(SidebarInset::new().child(SidebarTrigger::new()))
```

## Structure

| Part | What it does |
| --- | --- |
| `SidebarProvider` | Holds the open state that you pass with `open` and passes it to the parts. |
| `Sidebar` | The main collapsible sidebar panel. |
| `SidebarHeader` | Sticky at the top; use for branding, titles, or workspace switchers. |
| `SidebarFooter` | Sticky at the bottom; use for user menus, settings, or actions. |
| `SidebarContent` | Scrollable region between the header and footer. |
| `SidebarGroup` | Groups related navigation with optional label, action, and content areas. |
| `SidebarMenu` / `SidebarMenuItem` | Menu structure for links, badges, actions, and nested submenus. |
| `SidebarRail` | Resize handle for adjusting sidebar width when applicable. |
| `SidebarInset` | Wraps the main content; with `SidebarVariant::Inset` it becomes a rounded card. |
| `SidebarTrigger` | Control that toggles the sidebar open or collapsed. |

## SidebarProvider

The `SidebarProvider` component holds the state of the sidebar and shares it with the parts. Wrap the content of your window in a `SidebarProvider` and set the sidebar with the `sidebar` attribute.

| Attribute | Type | Description |
| --- | --- | --- |
| `open` | `bool` | Open state of the sidebar. Defaults to `true`. |
| `on_open_change` | `Fn(bool, &mut Window, &mut App)` | Called with the new open state. |
| `sidebar` | `Sidebar` | The sidebar, put on its side of the row. |

The sidebar is 256px wide. Use the `width` attribute of `Sidebar` to change it.

```rust
Sidebar::new().width(px(320.))
```

To toggle the sidebar, use the `cmd+b` keyboard shortcut on Mac and `ctrl+b` on Windows and Linux, after a click inside the provider.

When the window is narrower than 768px, the sidebar takes no space beside the inset. The trigger and the keyboard shortcut then open it as a 288px `Sheet` from its side, which Escape and a click on the backdrop close. The provider keeps that open state itself and never calls `on_open_change` for it, so `open` keeps the state of the wide window. Menus such as a `DropdownMenu` in the sidebar also open inside the sheet. The rail is hidden there. A sidebar with `SidebarCollapsible::None` stays beside the inset.

## Sidebar

The main `Sidebar` component used to render a collapsible sidebar.

| Attribute | Type | Description |
| --- | --- | --- |
| `side` | `SidebarSide::Left` or `SidebarSide::Right` | The side of the sidebar. |
| `variant` | `SidebarVariant::Sidebar`, `Floating` or `Inset` | The variant of the sidebar. |
| `collapsible` | `SidebarCollapsible::Offcanvas`, `Icon` or `None` | Collapsible state of the sidebar. |

| Value | Description |
| --- | --- |
| `SidebarCollapsible::Offcanvas` | A collapsible sidebar that slides in from the left or right. |
| `SidebarCollapsible::Icon` | A sidebar that collapses to icons. |
| `SidebarCollapsible::None` | A non-collapsible sidebar. |

Note: If you use the `SidebarVariant::Inset` variant, remember to wrap your main content in a `SidebarInset` component.

```rust
markup! {
    <SidebarProvider sidebar=<Sidebar variant={SidebarVariant::Inset} />>
        <SidebarInset>
            <div>"Content"</div>
        </SidebarInset>
    </SidebarProvider>
}
```

## SidebarHeader

Use the `SidebarHeader` component to add a sticky header to the sidebar.

```rust
markup! {
    <Sidebar>
        <SidebarHeader>
            <SidebarMenu>
                <SidebarMenuItem>
                    <DropdownMenu
                        open={self.open}
                        on_open_change={...}
                        trigger=<SidebarMenuButton>
                            "Select Workspace"
                            {Icon::new(IconName::ChevronDown).ml_auto()}
                        </SidebarMenuButton>
                    >
                        <DropdownMenuContent>
                            <DropdownMenuItem>"Acme Inc"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarHeader>
    </Sidebar>
}
```

## SidebarFooter

Use the `SidebarFooter` component to add a sticky footer to the sidebar.

```rust
markup! {
    <Sidebar>
        <SidebarFooter>
            <SidebarMenu>
                <SidebarMenuItem>
                    <SidebarMenuButton>
                        {Icon::new(IconName::User)}
                        "Username"
                    </SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarFooter>
    </Sidebar>
}
```

## SidebarContent

The `SidebarContent` component is used to wrap the content of the sidebar. This is where you add your `SidebarGroup` components. It is scrollable.

```rust
markup! {
    <Sidebar>
        <SidebarContent>
            <SidebarGroup />
            <SidebarGroup />
        </SidebarContent>
    </Sidebar>
}
```

## SidebarGroup

Use the `SidebarGroup` component to create a section within the sidebar.

A `SidebarGroup` has a `SidebarGroupLabel`, a `SidebarGroupContent` and an optional `SidebarGroupAction`, set with the `action` attribute.

```rust
markup! {
    <SidebarGroup
        action=<SidebarGroupAction on_click={...}>
            {Icon::new(IconName::Plus)}
        </SidebarGroupAction>
    >
        <SidebarGroupLabel>"Application"</SidebarGroupLabel>
        <SidebarGroupContent />
    </SidebarGroup>
}
```

To make a `SidebarGroup` collapsible, wrap its label in a `CollapsibleTrigger` and its content in a `CollapsibleContent`.

```rust
let chevron = if self.open {
    IconName::ChevronUp
} else {
    IconName::ChevronDown
};
markup! {
    <Collapsible>
        <SidebarGroup>
            <CollapsibleTrigger w_full open={self.open} on_open_change={...}>
                <SidebarGroupLabel w_full>
                    "Help"
                    {Icon::new(chevron).ml_auto()}
                </SidebarGroupLabel>
            </CollapsibleTrigger>
            <CollapsibleContent open={self.open}>
                <SidebarGroupContent />
            </CollapsibleContent>
        </SidebarGroup>
    </Collapsible>
}
```

## SidebarMenu

The `SidebarMenu` component is used for building a menu within a `SidebarGroup`.

```rust
markup! {
    <SidebarMenu>
        for (ix, project) in projects.iter().enumerate() {
            <SidebarMenuItem>
                <SidebarMenuButton id={("project", ix)}>
                    {Icon::new(project.icon)}
                    {project.name}
                </SidebarMenuButton>
            </SidebarMenuItem>
        }
    </SidebarMenu>
}
```

## SidebarMenuButton

The `SidebarMenuButton` component is used to render a menu button within a `SidebarMenuItem`.

The `SidebarMenuButton` reports clicks with `on_click`. Use the `is_active` attribute to mark a menu item as active.

```rust
markup! {
    <SidebarMenuButton is_active=true on_click={...}>"Home"</SidebarMenuButton>
}
```

## SidebarMenuAction

The `SidebarMenuAction` component is used to render a menu action within a `SidebarMenuItem`. Set it with the `action` attribute of the item.

```rust
markup! {
    <SidebarMenuItem
        action=<SidebarMenuAction on_click={...}>
            {Icon::new(IconName::Plus)}
        </SidebarMenuAction>
    >
        <SidebarMenuButton>
            {Icon::new(IconName::House)}
            "Home"
        </SidebarMenuButton>
    </SidebarMenuItem>
}
```

## SidebarMenuSub

The `SidebarMenuSub` component is used to render a submenu within a `SidebarMenu`.

```rust
markup! {
    <SidebarMenuItem>
        <SidebarMenuButton />
        <SidebarMenuSub>
            <SidebarMenuSubItem>
                <SidebarMenuSubButton />
            </SidebarMenuSubItem>
        </SidebarMenuSub>
    </SidebarMenuItem>
}
```

## SidebarMenuBadge

The `SidebarMenuBadge` component is used to render a badge within a `SidebarMenuItem`.

```rust
markup! {
    <SidebarMenuItem>
        <SidebarMenuButton />
        <SidebarMenuBadge>"24"</SidebarMenuBadge>
    </SidebarMenuItem>
}
```

## SidebarMenuSkeleton

The `SidebarMenuSkeleton` component is used to render a skeleton for a `SidebarMenu`.

```rust
markup! {
    <SidebarMenu>
        for ix in 0..5 {
            <SidebarMenuItem>
                <SidebarMenuSkeleton id={("skeleton", ix)} />
            </SidebarMenuItem>
        }
    </SidebarMenu>
}
```

## SidebarTrigger

Use the `SidebarTrigger` component to render a button that toggles the sidebar. To build your own trigger, flip the `open` value of your view in any click handler.

```rust
let view = cx.entity();
markup! {
    <Button on_click={move |_, _, cx| view.update(cx, |this, cx| {
        this.open = !this.open;
        cx.notify();
    })}>
        "Toggle Sidebar"
    </Button>
}
```

## SidebarRail

The `SidebarRail` component is used to render a rail within a `Sidebar`. This rail can be used to toggle the sidebar.

```rust
markup! {
    <Sidebar>
        <SidebarHeader />
        <SidebarContent>
            <SidebarGroup />
        </SidebarContent>
        <SidebarFooter />
        <SidebarRail />
    </Sidebar>
}
```

## Controlled Sidebar

The sidebar is controlled: keep `open` in your view and update it in `on_open_change`.

```rust
struct AppSidebar {
    open: bool,
}

impl Render for AppSidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <SidebarProvider
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                sidebar=<Sidebar />
            />
        }
    }
}
```

## Theming

We use the following theme colors to theme the sidebar.

| Field | Light | Dark |
| --- | --- | --- |
| `sidebar` | `hsl(0, 0%, 98%)` | `hsl(0, 0%, 9.1%)` |
| `sidebar_foreground` | `hsl(0, 0%, 0%)` | `hsl(0, 0%, 98%)` |
| `sidebar_primary` | `hsl(0, 0%, 9.1%)` | `hsl(225.3, 84.1%, 49%)` |
| `sidebar_primary_foreground` | `hsl(0, 0%, 98%)` | `hsl(0, 0%, 98%)` |
| `sidebar_accent` | `hsl(0, 0%, 96.1%)` | `hsl(0, 0%, 14.9%)` |
| `sidebar_accent_foreground` | `hsl(0, 0%, 9.1%)` | `hsl(0, 0%, 98%)` |
| `sidebar_border` | `hsl(0, 0%, 89.8%)` | `hsl(0, 0%, 100% / 10%)` |

## Styling

Here are some tips for styling the sidebar based on different states.

To hide a group while the sidebar is collapsed to icons, render it only while `open` is true. Below 768px the sidebar never collapses to icons, so also render it there.

```rust
markup! {
    <Sidebar collapsible={SidebarCollapsible::Icon}>
        <SidebarContent>
            if self.open {
                <SidebarGroup />
            }
        </SidebarContent>
    </Sidebar>
}
```

A `SidebarMenuAction` with `show_on_hover` is hidden until the pointer is over its item. Set `expanded` while the menu of the action is open, so that it stays visible.

```rust
markup! {
    <SidebarMenuItem
        action=<SidebarMenuAction show_on_hover=true expanded={self.menu_open} />
    >
        <SidebarMenuButton />
    </SidebarMenuItem>
}
```

## API Reference

Every part also takes the `Styled` attributes. Every part except `SidebarTrigger`, `SidebarRail`, `SidebarInput`, `SidebarSeparator` and `SidebarMenuSkeleton` also takes children.

| Attribute | Type | Default |
| --- | --- | --- |
| `SidebarProvider::id` | `impl Into<ElementId>` | call site |
| `SidebarProvider::open` | `bool` | `true` |
| `SidebarProvider::on_open_change` | `Fn(bool, &mut Window, &mut App)` | - |
| `SidebarProvider::sidebar` | `Sidebar` | - |
| `Sidebar::side` | `SidebarSide` | `Left` |
| `Sidebar::variant` | `SidebarVariant` | `Sidebar` |
| `Sidebar::collapsible` | `SidebarCollapsible` | `Offcanvas` |
| `Sidebar::width` | `Pixels` | `px(256.)` |
| `SidebarTrigger::id` | `impl Into<ElementId>` | call site |
| `SidebarRail::id` | `impl Into<ElementId>` | call site |
| `SidebarInput::id` | `impl Into<ElementId>` | call site |
| `SidebarInput::state` | `&Entity<InputState>` | - |
| `SidebarInput::placeholder` | `impl Into<SharedString>` | - |
| `SidebarContent::id` | `impl Into<ElementId>` | call site |
| `SidebarGroup::action` | `impl IntoElement` | - |
| `SidebarGroupAction::id` | `impl Into<ElementId>` | call site |
| `SidebarGroupAction::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `SidebarMenuItem::action` | `impl IntoElement` | - |
| `SidebarMenuButton::id` | `impl Into<ElementId>` | call site |
| `SidebarMenuButton::variant` | `SidebarMenuButtonVariant` | `Default` |
| `SidebarMenuButton::size` | `SidebarMenuButtonSize` | `Default` |
| `SidebarMenuButton::is_active` | `bool` | `false` |
| `SidebarMenuButton::disabled` | `bool` | `false` |
| `SidebarMenuButton::tooltip` | `impl Into<SharedString>` | - |
| `SidebarMenuButton::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `SidebarMenuAction::id` | `impl Into<ElementId>` | call site |
| `SidebarMenuAction::show_on_hover` | `bool` | `false` |
| `SidebarMenuAction::expanded` | `bool` | `false` |
| `SidebarMenuAction::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
| `SidebarMenuSkeleton::id` | `impl Into<ElementId>` | call site |
| `SidebarMenuSkeleton::show_icon` | `bool` | `false` |
| `SidebarMenuSubButton::id` | `impl Into<ElementId>` | call site |
| `SidebarMenuSubButton::size` | `SidebarMenuSubButtonSize` | `Medium` |
| `SidebarMenuSubButton::is_active` | `bool` | `false` |
| `SidebarMenuSubButton::disabled` | `bool` | `false` |
| `SidebarMenuSubButton::on_click` | `Fn(&ClickEvent, &mut Window, &mut App)` | - |
