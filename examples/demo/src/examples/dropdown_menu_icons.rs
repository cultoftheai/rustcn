use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuIcons {
    open: bool,
}

impl DropdownMenuIcons {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DropdownMenuIcons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open"</Button>
            >
                <DropdownMenuContent>
                    <DropdownMenuItem>{Icon::new(IconName::User)} "Profile"</DropdownMenuItem>
                    <DropdownMenuItem>{Icon::new(IconName::CreditCard)} "Billing"</DropdownMenuItem>
                    <DropdownMenuItem>{Icon::new(IconName::Settings)} "Settings"</DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>{Icon::new(IconName::LogOut)} "Log out"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
