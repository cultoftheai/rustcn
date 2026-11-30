use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [(&str, &str, &str); 3] = [
    (
        "billing",
        "How does billing work?",
        "We offer monthly and annual subscription plans. Billing is charged at the beginning of each cycle, and you can cancel anytime. All plans include automatic backups, 24/7 support, and unlimited team members.",
    ),
    (
        "security",
        "Is my data secure?",
        "Yes. We use end-to-end encryption, SOC 2 Type II compliance, and regular third-party security audits. All data is encrypted at rest and in transit using industry-standard protocols.",
    ),
    (
        "integration",
        "What integrations do you support?",
        "We integrate with 500+ popular tools including Slack, Zapier, Salesforce, HubSpot, and more. You can also build custom integrations using our REST API and webhooks.",
    ),
];

pub struct AccordionBorders {
    value: Vec<SharedString>,
}

impl AccordionBorders {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["billing".into()],
        }
    }
}

impl Render for AccordionBorders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Accordion
                max_w={px(384.)}
                border_1
                border_color={cx.theme().border}
                rounded={cx.theme().radius_lg}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                for (value, trigger, content) in ITEMS {
                    <AccordionItem value={value} trigger={trigger} px_4>
                        {content}
                    </AccordionItem>
                }
            </Accordion>
        }
    }
}
