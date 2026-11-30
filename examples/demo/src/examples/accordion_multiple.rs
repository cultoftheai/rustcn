use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [(&str, &str, &str); 3] = [
    (
        "notifications",
        "Notification Settings",
        "Manage how you receive notifications. You can enable email alerts for updates or push notifications for mobile devices.",
    ),
    (
        "privacy",
        "Privacy & Security",
        "Control your privacy settings and security preferences. Enable two-factor authentication, manage connected devices, review active sessions, and configure data sharing preferences. You can also download your data or delete your account.",
    ),
    (
        "billing",
        "Billing & Subscription",
        "View your current plan, payment history, and upcoming invoices. Update your payment method, change your subscription tier, or cancel your subscription.",
    ),
];

pub struct AccordionMultiple {
    value: Vec<SharedString>,
}

impl AccordionMultiple {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["notifications".into()],
        }
    }
}

impl Render for AccordionMultiple {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Accordion
                multiple=true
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
