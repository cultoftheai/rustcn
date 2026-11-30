use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [(&str, &str, &str); 3] = [
    (
        "item-1",
        "How do I reset my password?",
        "Click on 'Forgot Password' on the login page, enter your email address, and we'll send you a link to reset your password. The link will expire in 24 hours.",
    ),
    (
        "item-2",
        "Can I change my subscription plan?",
        "Yes, you can upgrade or downgrade your plan at any time from your account settings. Changes will be reflected in your next billing cycle.",
    ),
    (
        "item-3",
        "What payment methods do you accept?",
        "We accept all major credit cards, PayPal, and bank transfers. All payments are processed securely through our payment partners.",
    ),
];

pub struct AccordionBasic {
    value: Vec<SharedString>,
}

impl AccordionBasic {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["item-1".into()],
        }
    }
}

impl Render for AccordionBasic {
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
                for (value, trigger, content) in ITEMS {
                    <AccordionItem value={value} trigger={trigger}>
                        {content}
                    </AccordionItem>
                }
            </Accordion>
        }
    }
}
