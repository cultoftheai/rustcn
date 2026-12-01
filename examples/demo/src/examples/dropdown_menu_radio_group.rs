use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuRadioGroupDemo {
    open: bool,
    position: SharedString,
}

impl DropdownMenuRadioGroupDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            position: "bottom".into(),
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

impl Render for DropdownMenuRadioGroupDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open"</Button>
            >
                <DropdownMenuContent w={px(128.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Panel Position"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup
                            value={self.position.clone()}
                            on_change={Self::set(&view, |this, position| this.position = position)}
                        >
                            <DropdownMenuRadioItem value="top">"Top"</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="bottom">"Bottom"</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="right">"Right"</DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
