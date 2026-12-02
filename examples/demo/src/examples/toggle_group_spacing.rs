use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [(&str, &str); 4] = [
    ("top", "Top"),
    ("bottom", "Bottom"),
    ("left", "Left"),
    ("right", "Right"),
];

pub struct ToggleGroupSpacing {
    value: Vec<SharedString>,
}

impl ToggleGroupSpacing {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec!["top".into()],
        }
    }
}

impl Render for ToggleGroupSpacing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <ToggleGroup
                size={ToggleSize::Small}
                variant={ToggleVariant::Outline}
                spacing={px(8.)}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                for (value, label) in ITEMS {
                    <ToggleGroupItem value={value}>{label}</ToggleGroupItem>
                }
            </ToggleGroup>
        }
    }
}
