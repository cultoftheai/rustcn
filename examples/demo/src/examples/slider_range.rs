use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SliderRange {
    value: Vec<f32>,
}

impl SliderRange {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec![25., 50.],
        }
    }
}

impl Render for SliderRange {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Slider
                value={self.value.clone()}
                max={100.}
                step={5.}
                w_full
                max_w={px(320.)}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            />
        }
    }
}
