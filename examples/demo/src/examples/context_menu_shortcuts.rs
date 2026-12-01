use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ContextMenuShortcuts {
    open: bool,
}

impl ContextMenuShortcuts {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for ContextMenuShortcuts {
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
                        <ContextMenuItem shortcut="⌘[">"Back"</ContextMenuItem>
                        <ContextMenuItem shortcut="⌘]" disabled=true>"Forward"</ContextMenuItem>
                        <ContextMenuItem shortcut="⌘R">"Reload"</ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuItem shortcut="⌘S">"Save"</ContextMenuItem>
                        <ContextMenuItem shortcut="⇧⌘S">"Save As..."</ContextMenuItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        }
    }
}
