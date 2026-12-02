use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SliderControlled {
    value: Vec<f32>,
}

impl SliderControlled {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec![0.3, 0.7],
        }
    }
}

impl Render for SliderControlled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let text = self
            .value
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        markup! {
            <div flex flex_col w_full max_w={px(320.)} gap_3>
                <div flex items_center justify_between gap_2>
                    <Label>"Temperature"</Label>
                    <div
                        text_size={cx.theme().text_sm}
                        line_height={px(20.)}
                        text_color={cx.theme().muted_foreground}
                    >
                        {text}
                    </div>
                </div>
                <Slider
                    value={self.value.clone()}
                    min={0.}
                    max={1.}
                    step={0.1}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                />
            </div>
        }
    }
}
