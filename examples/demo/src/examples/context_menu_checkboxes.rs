use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ContextMenuCheckboxes {
    open: bool,
    bookmarks: bool,
    full_urls: bool,
    developer_tools: bool,
}

impl ContextMenuCheckboxes {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            bookmarks: true,
            full_urls: false,
            developer_tools: true,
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

impl Render for ContextMenuCheckboxes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let view = cx.entity();
        markup! {
            <ContextMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<div flex w={px(320.)} h={px(180.)} items_center justify_center rounded={theme.radius_xl} border_1 border_dashed border_color={theme.border} text_size={theme.text_sm}>"Right click here"</div>
            >
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuCheckboxItem
                            checked={self.bookmarks}
                            on_change={Self::set(&view, |this, checked| this.bookmarks = checked)}
                        >
                            "Show Bookmarks Bar"
                        </ContextMenuCheckboxItem>
                        <ContextMenuCheckboxItem
                            checked={self.full_urls}
                            on_change={Self::set(&view, |this, checked| this.full_urls = checked)}
                        >
                            "Show Full URLs"
                        </ContextMenuCheckboxItem>
                        <ContextMenuCheckboxItem
                            checked={self.developer_tools}
                            on_change={Self::set(&view, |this, checked| this.developer_tools = checked)}
                        >
                            "Show Developer Tools"
                        </ContextMenuCheckboxItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        }
    }
}
