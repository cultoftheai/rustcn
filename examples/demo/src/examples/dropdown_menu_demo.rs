use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuDemo {
    open: bool,
}

impl DropdownMenuDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DropdownMenuDemo {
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
                <DropdownMenuContent w={px(160.)} align={DropdownMenuAlign::Start}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                        <DropdownMenuItem shortcut="⇧⌘P">"Profile"</DropdownMenuItem>
                        <DropdownMenuItem shortcut="⌘B">"Billing"</DropdownMenuItem>
                        <DropdownMenuItem shortcut="⌘S">"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Team"</DropdownMenuItem>
                        <DropdownMenuSub trigger=<DropdownMenuSubTrigger>"Invite users"</DropdownMenuSubTrigger>>
                            <DropdownMenuItem>"Email"</DropdownMenuItem>
                            <DropdownMenuItem>"Message"</DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>"More..."</DropdownMenuItem>
                        </DropdownMenuSub>
                        <DropdownMenuItem shortcut="⌘+T">"New Team"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                        <DropdownMenuItem>"Support"</DropdownMenuItem>
                        <DropdownMenuItem disabled=true>"API"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem shortcut="⇧⌘Q">"Log out"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
