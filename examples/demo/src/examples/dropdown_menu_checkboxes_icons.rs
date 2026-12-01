use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuCheckboxesIcons {
    open: bool,
    email: bool,
    sms: bool,
    push: bool,
}

impl DropdownMenuCheckboxesIcons {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            email: true,
            sms: false,
            push: true,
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

impl Render for DropdownMenuCheckboxesIcons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Notifications"</Button>
            >
                <DropdownMenuContent w={px(192.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Notification Preferences"</DropdownMenuLabel>
                        <DropdownMenuCheckboxItem
                            checked={self.email}
                            on_change={Self::set(&view, |this, checked| this.email = checked)}
                        >
                            {Icon::new(IconName::Mail)}
                            "Email notifications"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem
                            checked={self.sms}
                            on_change={Self::set(&view, |this, checked| this.sms = checked)}
                        >
                            {Icon::new(IconName::MessageSquare)}
                            "SMS notifications"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem
                            checked={self.push}
                            on_change={Self::set(&view, |this, checked| this.push = checked)}
                        >
                            {Icon::new(IconName::Bell)}
                            "Push notifications"
                        </DropdownMenuCheckboxItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
