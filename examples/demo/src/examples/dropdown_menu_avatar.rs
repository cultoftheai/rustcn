use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuAvatar {
    open: bool,
}

impl DropdownMenuAvatar {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DropdownMenuAvatar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<Button
                    variant={ButtonVariant::Ghost}
                    size={ButtonSize::Icon}
                    rounded_full
                    expanded={self.open}
                >
                    <Avatar image="images/shadcn.jpg" fallback="LR" />
                </Button>
            >
                <DropdownMenuContent align={DropdownMenuAlign::End}>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>{Icon::new(IconName::BadgeCheck)} "Account"</DropdownMenuItem>
                        <DropdownMenuItem>{Icon::new(IconName::CreditCard)} "Billing"</DropdownMenuItem>
                        <DropdownMenuItem>{Icon::new(IconName::Bell)} "Notifications"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>{Icon::new(IconName::LogOut)} "Sign Out"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
