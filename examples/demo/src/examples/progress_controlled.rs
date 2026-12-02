use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct ProgressControlled {
    value: f32,
}

impl ProgressControlled {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: 50. }
    }
}

impl Render for ProgressControlled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div flex flex_col w_full max_w={px(384.)} gap_4>
                <Progress value={self.value} w_full />
                <Slider
                    value={[self.value]}
                    min={0.}
                    max={100.}
                    step={1.}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value[0];
                        cx.notify();
                    })}
                />
            </div>
        }
    }
}
