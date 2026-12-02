use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ToggleGroupOutline {
    value: Vec<SharedString>,
}

impl ToggleGroupOutline {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["all".into()],
        }
    }
}

impl Render for ToggleGroupOutline {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <ToggleGroup
                variant={ToggleVariant::Outline}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <ToggleGroupItem value="all">"All"</ToggleGroupItem>
                <ToggleGroupItem value="missed">"Missed"</ToggleGroupItem>
            </ToggleGroup>
        }
    }
}
