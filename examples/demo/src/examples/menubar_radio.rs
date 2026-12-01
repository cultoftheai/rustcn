use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct MenubarRadio {
    user: SharedString,
    theme: SharedString,
}

impl MenubarRadio {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            user: "benoit".into(),
            theme: "system".into(),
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

impl Render for MenubarRadio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Menubar w={px(288.)}>
                <MenubarMenu trigger="Profiles">
                    <MenubarContent>
                        <MenubarRadioGroup
                            value={self.user.clone()}
                            on_change={Self::set(&view, |this, user| this.user = user)}
                        >
                            <MenubarRadioItem value="andy">"Andy"</MenubarRadioItem>
                            <MenubarRadioItem value="benoit">"Benoit"</MenubarRadioItem>
                            <MenubarRadioItem value="luis">"Luis"</MenubarRadioItem>
                        </MenubarRadioGroup>
                        <MenubarSeparator />
                        <MenubarItem inset=true>"Edit..."</MenubarItem>
                        <MenubarItem inset=true>"Add Profile..."</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu trigger="Theme">
                    <MenubarContent>
                        <MenubarRadioGroup
                            value={self.theme.clone()}
                            on_change={Self::set(&view, |this, theme| this.theme = theme)}
                        >
                            <MenubarRadioItem value="light">"Light"</MenubarRadioItem>
                            <MenubarRadioItem value="dark">"Dark"</MenubarRadioItem>
                            <MenubarRadioItem value="system">"System"</MenubarRadioItem>
                        </MenubarRadioGroup>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        }
    }
}
