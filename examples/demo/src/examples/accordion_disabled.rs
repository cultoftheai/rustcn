use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AccordionDisabled {
    value: Vec<SharedString>,
}

impl AccordionDisabled {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: Vec::new() }
    }
}

impl Render for AccordionDisabled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Accordion
                max_w={px(384.)}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <AccordionItem value="item-1" trigger="Can I access my account history?">
                    "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard."
                </AccordionItem>
                <AccordionItem value="item-2" trigger="Premium feature information" disabled=true>
                    "This section contains information about premium features. Upgrade your plan to access this content."
                </AccordionItem>
                <AccordionItem value="item-3" trigger="How do I update my email address?">
                    "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change."
                </AccordionItem>
            </Accordion>
        }
    }
}
