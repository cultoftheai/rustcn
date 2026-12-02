use gpui::{Context, IntoElement, Render, SharedString, Window, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleGroupVertical {
    value: Vec<SharedString>,
}

impl ToggleGroupVertical {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["bold".into(), "italic".into()],
        }
    }
}

impl Render for ToggleGroupVertical {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <ToggleGroup
                multiple=true
                orientation={ToggleGroupOrientation::Vertical}
                spacing={px(4.)}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ToggleGroupItem value="bold" icon={IconName::Bold} />
                <ToggleGroupItem value="italic" icon={IconName::Italic} />
                <ToggleGroupItem value="underline" icon={IconName::Underline} />
            </ToggleGroup>
        }
    }
}
