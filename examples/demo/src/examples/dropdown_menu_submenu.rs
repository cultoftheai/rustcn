use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuSubmenu {
    open: bool,
}

impl DropdownMenuSubmenu {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DropdownMenuSubmenu {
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
                        <DropdownMenuItem>"Team"</DropdownMenuItem>
                        <DropdownMenuSub trigger=<DropdownMenuSubTrigger>"Invite users"</DropdownMenuSubTrigger>>
                            <DropdownMenuItem>"Email"</DropdownMenuItem>
                            <DropdownMenuItem>"Message"</DropdownMenuItem>
                            <DropdownMenuSub trigger=<DropdownMenuSubTrigger>"More options"</DropdownMenuSubTrigger>>
                                <DropdownMenuItem>"Calendly"</DropdownMenuItem>
                                <DropdownMenuItem>"Slack"</DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem>"Webhook"</DropdownMenuItem>
                            </DropdownMenuSub>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>"Advanced..."</DropdownMenuItem>
                        </DropdownMenuSub>
                        <DropdownMenuItem shortcut="⌘+T">"New Team"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
