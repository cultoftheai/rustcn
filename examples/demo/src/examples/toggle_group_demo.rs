use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleGroupDemo {
    value: Vec<SharedString>,
}

impl ToggleGroupDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: Vec::new() }
    }
}

impl Render for ToggleGroupDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <ToggleGroup
                variant={ToggleVariant::Outline}
                multiple=true
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ToggleGroupItem value="bold" icon={IconName::Bold} />
                <ToggleGroupItem value="italic" icon={IconName::Italic} />
                <ToggleGroupItem value="strikethrough" icon={IconName::Underline} />
            </ToggleGroup>
        }
    }
}
