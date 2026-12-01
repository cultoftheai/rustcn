use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuCheckboxes {
    open: bool,
    status_bar: bool,
    activity_bar: bool,
    panel: bool,
}

impl DropdownMenuCheckboxes {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            status_bar: true,
            activity_bar: false,
            panel: false,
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

impl Render for DropdownMenuCheckboxes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open"</Button>
            >
                <DropdownMenuContent w={px(160.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                        <DropdownMenuCheckboxItem
                            checked={self.status_bar}
                            on_change={Self::set(&view, |this, checked| this.status_bar = checked)}
                        >
                            "Status Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem
                            checked={self.activity_bar}
                            on_change={Self::set(&view, |this, checked| this.activity_bar = checked)}
                            disabled=true
                        >
                            "Activity Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem
                            checked={self.panel}
                            on_change={Self::set(&view, |this, checked| this.panel = checked)}
                        >
                            "Panel"
                        </DropdownMenuCheckboxItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
