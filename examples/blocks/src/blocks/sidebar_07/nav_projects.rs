//! The "Projects" group: projects with a menu of actions each, and a "More" item.

use gpui::{AnyElement, Context, IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::Sidebar07;
use super::data::{PROJECTS, Project};

/// The "Projects" group.
pub fn nav_projects(block: &Sidebar07, cx: &Context<Sidebar07>) -> impl IntoElement {
    let muted = cx.theme().sidebar_foreground.opacity(0.7);
    let items: Vec<AnyElement> = PROJECTS
        .iter()
        .enumerate()
        .map(|(ix, project)| project_item(ix, project, block.project_menu == Some(ix), cx))
        .collect();
    markup! {
        <SidebarGroup>
            <SidebarGroupLabel>"Projects"</SidebarGroupLabel>
            <SidebarMenu>
                {..items}
                <SidebarMenuItem>
                    <SidebarMenuButton text_color={muted}>
                        {Icon::new(IconName::Ellipsis)}
                        "More"
                    </SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarGroup>
    }
}

/// A project button with an action that shows on hover and opens the menu of the project.
fn project_item(ix: usize, project: &Project, open: bool, cx: &Context<Sidebar07>) -> AnyElement {
    let view = cx.entity();
    markup! {
        <SidebarMenuItem
            action=<DropdownMenu
                id={("project-menu", ix)}
                open={open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.project_menu = open.then_some(ix);
                    cx.notify();
                })}
                trigger={action(ix, open, cx.theme())}
            >
                <DropdownMenuContent
                    side={DropdownMenuSide::Right}
                    align={DropdownMenuAlign::Start}
                    w_auto
                >
                    <DropdownMenuItem>{Icon::new(IconName::Folder)} "View Project"</DropdownMenuItem>
                    <DropdownMenuItem>{Icon::new(IconName::ArrowRight)} "Share Project"</DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>
                        {Icon::new(IconName::Trash2)}
                        "Delete Project"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        >
            <SidebarMenuButton id={("project", ix)}>
                {Icon::new(project.icon)}
                {project.name}
            </SidebarMenuButton>
        </SidebarMenuItem>
    }
    .into_any_element()
}

/// The "more" action of a project, on a muted background while its menu is open.
fn action(ix: usize, open: bool, theme: &Theme) -> SidebarMenuAction {
    markup! {
        <SidebarMenuAction id={("project-action", ix)} show_on_hover=true expanded={open}>
            {Icon::new(IconName::Ellipsis)}
        </SidebarMenuAction>
    }
    .when(open, |action| action.bg(theme.muted))
}
