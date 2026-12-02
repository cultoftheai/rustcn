use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupDemo {
    value: SharedString,
}

impl RadioGroupDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "comfortable".into(),
        }
    }
}

impl Render for RadioGroupDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <RadioGroup
                w_auto
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <RadioGroupItem value="default">"Default"</RadioGroupItem>
                <RadioGroupItem value="comfortable">"Comfortable"</RadioGroupItem>
                <RadioGroupItem value="compact">"Compact"</RadioGroupItem>
            </RadioGroup>
        }
    }
}
