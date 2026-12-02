use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ButtonGroupDropdown {
    open: bool,
}

impl ButtonGroupDropdown {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for ButtonGroupDropdown {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <ButtonGroup>
                <Button variant={ButtonVariant::Outline}>"Follow"</Button>
                <DropdownMenu
                    open={self.open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                    trigger=<Button variant={ButtonVariant::Outline} expanded={self.open} pl_2>
                        {Icon::new(IconName::ChevronDown)}
                    </Button>
                >
                    <DropdownMenuContent align={DropdownMenuAlign::End} w={px(176.)}>
                        <DropdownMenuGroup>
                            <DropdownMenuItem>{Icon::new(IconName::VolumeOff)} "Mute Conversation"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Check)} "Mark as Read"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::TriangleAlert)} "Report Conversation"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::UserRoundX)} "Block User"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Share)} "Share Conversation"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Copy)} "Copy Conversation"</DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem variant={DropdownMenuItemVariant::Destructive}>{Icon::new(IconName::Trash)} "Delete Conversation"</DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
        }
    }
}
