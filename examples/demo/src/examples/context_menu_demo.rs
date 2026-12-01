use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ContextMenuDemo {
    open: bool,
    full_urls: bool,
}

impl ContextMenuDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            full_urls: false,
        }
    }

    fn set<T: 'static>(
        view: &Entity<Self>,
        apply: fn(&mut Self, T),
    ) -> impl Fn(T, &mut Window, &mut App) + 'static {
        let view = view.clone();
        move |value, _, cx| {
            view.update(cx, |this, cx| {
                apply(this, value);
                cx.notify();
            })
        }
    }
}

impl Render for ContextMenuDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let view = cx.entity();
        markup! {
            <ContextMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<div flex w={px(320.)} h={px(180.)} items_center justify_center rounded={theme.radius_xl} border_1 border_dashed border_color={theme.border} text_size={theme.text_sm}>"Right click here"</div>
            >
                <ContextMenuContent w={px(192.)}>
                    <ContextMenuGroup>
                        <ContextMenuItem shortcut="⌘[">"Back"</ContextMenuItem>
                        <ContextMenuItem shortcut="⌘]" disabled=true>"Forward"</ContextMenuItem>
                        <ContextMenuItem shortcut="⌘R">"Reload"</ContextMenuItem>
                        <ContextMenuSub w={px(176.)} trigger=<ContextMenuSubTrigger>"More Tools"</ContextMenuSubTrigger>>
                            <ContextMenuGroup>
                                <ContextMenuItem>"Save Page..."</ContextMenuItem>
                                <ContextMenuItem>"Create Shortcut..."</ContextMenuItem>
                                <ContextMenuItem>"Name Window..."</ContextMenuItem>
                            </ContextMenuGroup>
                            <ContextMenuSeparator />
                            <ContextMenuGroup>
                                <ContextMenuItem>"Developer Tools"</ContextMenuItem>
                            </ContextMenuGroup>
                            <ContextMenuSeparator />
                            <ContextMenuGroup>
                                <ContextMenuItem variant={ContextMenuItemVariant::Destructive}>"Delete"</ContextMenuItem>
                            </ContextMenuGroup>
                        </ContextMenuSub>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuCheckboxItem checked=true>"Show Bookmarks"</ContextMenuCheckboxItem>
                        <ContextMenuCheckboxItem
                            checked={self.full_urls}
                            on_change={Self::set(&view, |this, checked| this.full_urls = checked)}
                        >
                            "Show Full URLs"
                        </ContextMenuCheckboxItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuLabel>"People"</ContextMenuLabel>
                        <ContextMenuRadioGroup value="pedro">
                            <ContextMenuRadioItem value="pedro">"Pedro Duarte"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="colm">"Colm Tuite"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        }
    }
}
