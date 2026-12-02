use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SliderMultiple {
    value: Vec<f32>,
}

impl SliderMultiple {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec![10., 20., 70.],
        }
    }
}

impl Render for SliderMultiple {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Slider
                value={self.value.clone()}
                max={100.}
                step={10.}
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
