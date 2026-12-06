//! The user menu in the sidebar footer.

use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::data::USER;
use super::{Sidebar07, text_column};

/// The user as a large menu button that opens the account menu.
pub fn nav_user(block: &Sidebar07, cx: &Context<Sidebar07>) -> impl IntoElement {
    let theme = cx.theme();
    let view = cx.entity();
    let open = block.user_menu_open;
    markup! {
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu
                    open={open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.user_menu_open = open;
                        cx.notify();
                    })}
                    trigger={trigger(open, theme)}
                >
                    <DropdownMenuContent
                        side={DropdownMenuSide::Right}
                        align={DropdownMenuAlign::End}
                        side_offset={px(4.)}
                        w_auto
                    >
                        <DropdownMenuGroup>
                            <DropdownMenuLabel p_0>
                                <div flex items_center gap_2 px_1 py_1p5 text_sm font_weight={FontWeight::NORMAL}>
                                    {avatar()}
                                    {text_column(USER.name, USER.email)}
                                </div>
                            </DropdownMenuLabel>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::Sparkles)} "Upgrade to Pro"</DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::BadgeCheck)} "Account"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::CreditCard)} "Billing"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Bell)} "Notifications"</DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>{Icon::new(IconName::LogOut)} "Log out"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    }
}

/// The large menu button of the user, on a muted background while its menu is open.
fn trigger(open: bool, theme: &Theme) -> SidebarMenuButton {
    markup! {
        <SidebarMenuButton size={SidebarMenuButtonSize::Large}>
            {avatar()}
            {text_column(USER.name, USER.email)}
            {Icon::new(IconName::ChevronsUpDown).ml_auto()}
        </SidebarMenuButton>
    }
    .when(open, |button| button.bg(theme.muted))
}

/// The avatar of the user.
fn avatar() -> Avatar {
    markup! { <Avatar image={USER.avatar} fallback="CN" /> }
}
