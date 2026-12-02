use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SliderVertical {
    values: [Vec<f32>; 2],
}

impl SliderVertical {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            values: [vec![50.], vec![25.]],
        }
    }
}

impl Render for SliderVertical {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div flex w_full max_w={px(320.)} items_center justify_center gap_6>
                for (ix, value) in self.values.iter().enumerate() {
                    <Slider
                        id={("slider-vertical", ix)}
                        value={value.clone()}
                        max={100.}
                        step={1.}
                        orientation={SliderOrientation::Vertical}
                        h={px(160.)}
                        on_change={{
                            let entity = entity.clone();
                            move |value, _, cx| entity.update(cx, |this, cx| {
                                this.values[ix] = value;
                                cx.notify();
                            })
                        }}
                    />
                }
            </div>
        }
    }
}
