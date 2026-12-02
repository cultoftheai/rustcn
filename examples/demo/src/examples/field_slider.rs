use gpui::{
    Context, FontWeight, HighlightStyle, IntoElement, Render, StyledText, Window, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldSlider {
    value: Vec<f32>,
}

impl FieldSlider {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: vec![200., 800.],
        }
    }

    fn range(&self) -> StyledText {
        let (low, high) = (self.value[0].to_string(), self.value[1].to_string());
        let prefix = "Set your budget range ($";
        let text = format!("{prefix}{low} - {high}).");
        let medium = HighlightStyle {
            font_weight: Some(FontWeight::MEDIUM),
            ..Default::default()
        };
        let low_start = prefix.len();
        let high_start = low_start + low.len() + 3;
        StyledText::new(text).with_highlights([
            (low_start..low_start + low.len(), medium),
            (high_start..high_start + high.len(), medium),
        ])
    }
}

impl Render for FieldSlider {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Field max_w={px(320.)}>
                <FieldTitle>"Price Range"</FieldTitle>
                <FieldDescription>{self.range()}</FieldDescription>
                <Slider
                    value={self.value.clone()}
                    min={0.}
                    max={1000.}
                    step={10.}
                    mt_2
                    w_full
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                />
            </Field>
        }
    }
}
