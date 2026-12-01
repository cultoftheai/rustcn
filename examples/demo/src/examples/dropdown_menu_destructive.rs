use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuDestructive {
    open: bool,
}

impl DropdownMenuDestructive {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DropdownMenuDestructive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Actions"</Button>
            >
                <DropdownMenuContent>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>{Icon::new(IconName::Pencil)} "Edit"</DropdownMenuItem>
                        <DropdownMenuItem>{Icon::new(IconName::Share)} "Share"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>{Icon::new(IconName::Trash)} "Delete"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
