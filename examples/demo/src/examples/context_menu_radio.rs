use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ContextMenuRadio {
    open: bool,
    user: SharedString,
    theme: SharedString,
}

impl ContextMenuRadio {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            user: "pedro".into(),
            theme: "light".into(),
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

impl Render for ContextMenuRadio {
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
                        <ContextMenuLabel>"People"</ContextMenuLabel>
                        <ContextMenuRadioGroup
                            value={self.user.clone()}
                            on_change={Self::set(&view, |this, user| this.user = user)}
                        >
                            <ContextMenuRadioItem value="pedro">"Pedro Duarte"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="colm">"Colm Tuite"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuLabel>"Theme"</ContextMenuLabel>
                        <ContextMenuRadioGroup
                            value={self.theme.clone()}
                            on_change={Self::set(&view, |this, theme| this.theme = theme)}
                        >
                            <ContextMenuRadioItem value="light">"Light"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="dark">"Dark"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="system">"System"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        }
    }
}
