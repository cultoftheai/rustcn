use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DropdownMenuRadioIcons {
    open: bool,
    payment_method: SharedString,
}

impl DropdownMenuRadioIcons {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            payment_method: "card".into(),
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

impl Render for DropdownMenuRadioIcons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <DropdownMenu
                open={self.open}
                on_open_change={Self::set(&view, |this, open| this.open = open)}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Payment Method"</Button>
            >
                <DropdownMenuContent min_w={px(224.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Select Payment Method"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup
                            value={self.payment_method.clone()}
                            on_change={Self::set(&view, |this, method| this.payment_method = method)}
                        >
                            <DropdownMenuRadioItem value="card">{Icon::new(IconName::CreditCard)} "Credit Card"</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="paypal">{Icon::new(IconName::Wallet)} "PayPal"</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="bank">{Icon::new(IconName::Building2)} "Bank Transfer"</DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}
