use gpui::{Context, FontWeight, IntoElement, Render, SharedString, Window, prelude::*, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupDisabled {
    value: SharedString,
}

impl RadioGroupDisabled {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "option2".into(),
        }
    }
}

impl Render for RadioGroupDisabled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <RadioGroup
                w_auto
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <RadioGroupItem value="option1" disabled=true gap_2 font_weight={FontWeight::NORMAL} line_height={relative(1.375)}>
                    "Disabled"
                </RadioGroupItem>
                <RadioGroupItem value="option2" gap_2 font_weight={FontWeight::NORMAL} line_height={relative(1.375)}>
                    "Option 2"
                </RadioGroupItem>
                <RadioGroupItem value="option3" gap_2 font_weight={FontWeight::NORMAL} line_height={relative(1.375)}>
                    "Option 3"
                </RadioGroupItem>
            </RadioGroup>
        }
    }
}
