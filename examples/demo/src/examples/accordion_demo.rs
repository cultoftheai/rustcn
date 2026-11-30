use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AccordionDemo {
    value: Vec<SharedString>,
}

impl AccordionDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["shipping".into()],
        }
    }
}

impl Render for AccordionDemo {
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
                <AccordionItem value="shipping" trigger="What are your shipping options?">
                    "We offer standard (5-7 days), express (2-3 days), and overnight shipping. Free shipping on international orders."
                </AccordionItem>
                <AccordionItem value="returns" trigger="What is your return policy?">
                    "Returns accepted within 30 days. Items must be unused and in original packaging. Refunds processed within 5-7 business days."
                </AccordionItem>
                <AccordionItem value="support" trigger="How can I contact customer support?">
                    "Reach us via email, live chat, or phone. We respond within 24 hours during business days."
                </AccordionItem>
            </Accordion>
        }
    }
}
