use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ContextMenuDestructive {
    open: bool,
}

impl ContextMenuDestructive {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for ContextMenuDestructive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let view = cx.entity();
        markup! {
            <ContextMenu
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<div flex w={px(320.)} h={px(180.)} items_center justify_center rounded={theme.radius_xl} border_1 border_dashed border_color={theme.border} text_size={theme.text_sm}>"Right click here"</div>
            >
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuItem>{Icon::new(IconName::Pencil)} "Edit"</ContextMenuItem>
                        <ContextMenuItem>{Icon::new(IconName::Share)} "Share"</ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuItem variant={ContextMenuItemVariant::Destructive}>{Icon::new(IconName::Trash)} "Delete"</ContextMenuItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        }
    }
}
