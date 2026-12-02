use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct LabelDemo {
    checked: bool,
}

impl LabelDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { checked: false }
    }
}

impl Render for LabelDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <div flex gap_2>
                <Checkbox
                    id="terms"
                    checked={self.checked}
                    on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                        this.checked = checked;
                        cx.notify();
                    })}
                />
                <Label on_click={move |_, _, cx| label.update(cx, |this, cx| {
                    this.checked = !this.checked;
                    cx.notify();
                })}>
                    "Accept terms and conditions"
                </Label>
            </div>
        }
    }
}
