use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [(&str, &str, &str); 3] = [
    (
        "plans",
        "What subscription plans do you offer?",
        "We offer three subscription tiers: Starter ($9/month), Professional ($29/month), and Enterprise ($99/month). Each plan includes increasing storage limits, API access, priority support, and team collaboration features.",
    ),
    (
        "billing",
        "How does billing work?",
        "Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers. You'll receive an invoice via email after each payment.",
    ),
    (
        "cancel",
        "How do I cancel my subscription?",
        "You can cancel your subscription anytime from your account settings. There are no cancellation fees or penalties. Your access will continue until the end of your current billing period.",
    ),
];

pub struct AccordionCard {
    value: Vec<SharedString>,
}

impl AccordionCard {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["plans".into()],
        }
    }
}

impl Render for AccordionCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Card w_full max_w={px(384.)}>
                <CardHeader>
                    <CardTitle>"Subscription & Billing"</CardTitle>
                    <CardDescription>
                        "Common questions about your account, plans, payments and cancellations."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Accordion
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
                </CardContent>
            </Card>
        }
    }
}
