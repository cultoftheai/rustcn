use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AvatarDropdown {
    open: bool,
}

impl AvatarDropdown {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for AvatarDropdown {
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
                    <Avatar image="images/shadcn.jpg" fallback="CN" />
                </Button>
            >
                <DropdownMenuContent w={px(128.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>"Log out"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
