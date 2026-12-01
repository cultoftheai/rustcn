use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuShortcuts {
    open: bool,
}

impl DropdownMenuShortcuts {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DropdownMenuShortcuts {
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
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                        <DropdownMenuItem shortcut="⇧⌘P">"Profile"</DropdownMenuItem>
                        <DropdownMenuItem shortcut="⌘B">"Billing"</DropdownMenuItem>
                        <DropdownMenuItem shortcut="⌘S">"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem shortcut="⇧⌘Q">"Log out"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
