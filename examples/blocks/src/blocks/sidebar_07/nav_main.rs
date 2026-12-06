//! The "Platform" group: collapsible navigation items with sub-items.

use gpui::{AnyElement, Context, Entity, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::Sidebar07;
use super::data::{NAV_MAIN, NavItem};

/// The "Platform" group.
pub fn nav_main(block: &Sidebar07, cx: &Context<Sidebar07>) -> impl IntoElement {
    let items: Vec<AnyElement> = NAV_MAIN
        .iter()
        .enumerate()
        .map(|(ix, item)| nav_item(ix, item, block.nav_open[ix], cx.entity()))
        .collect();
    markup! {
        <SidebarGroup>
            <SidebarGroupLabel>"Platform"</SidebarGroupLabel>
            <SidebarMenu>{..items}</SidebarMenu>
        </SidebarGroup>
    }
}

/// A menu button that shows or hides the sub-items of `item`, with a chevron that points down
/// while they show.
fn nav_item(ix: usize, item: &NavItem, open: bool, view: Entity<Sidebar07>) -> AnyElement {
    let chevron = if open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };
    markup! {
        <Collapsible>
            <SidebarMenuItem>
                <CollapsibleTrigger
                    id={("nav", ix)}
                    w_full
                    open={open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.nav_open[ix] = open;
                        cx.notify();
                    })}
                >
                    <SidebarMenuButton id={("nav-button", ix)} tooltip={item.title}>
                        {Icon::new(item.icon)}
                        <div flex_1 min_w_0>{item.title}</div>
                        {Icon::new(chevron)}
                    </SidebarMenuButton>
                </CollapsibleTrigger>
                <CollapsibleContent open={open}>
                    <SidebarMenuSub>
                        for (sub, title) in item.items.iter().enumerate() {
                            <SidebarMenuSubItem>
                                <SidebarMenuSubButton id={("nav-sub", ix * 10 + sub)}>
                                    {*title}
                                </SidebarMenuSubButton>
                            </SidebarMenuSubItem>
                        }
                    </SidebarMenuSub>
                </CollapsibleContent>
            </SidebarMenuItem>
        </Collapsible>
    }
    .into_any_element()
}
