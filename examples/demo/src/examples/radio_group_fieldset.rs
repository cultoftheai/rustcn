use gpui::{Context, FontWeight, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupFieldset {
    value: SharedString,
}

impl RadioGroupFieldset {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "monthly".into(),
        }
    }
}

impl Render for RadioGroupFieldset {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <FieldSet w_full max_w={px(320.)}>
                <FieldLegend variant={FieldLegendVariant::Label}>"Subscription Plan"</FieldLegend>
                <FieldDescription>"Yearly and lifetime plans offer significant savings."</FieldDescription>
                <RadioGroup
                    value={self.value.clone()}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                >
                    <RadioGroupItem value="monthly" gap_2>
                        <FieldLabel font_weight={FontWeight::NORMAL}>"Monthly ($9.99/month)"</FieldLabel>
                    </RadioGroupItem>
                    <RadioGroupItem value="yearly" gap_2>
                        <FieldLabel font_weight={FontWeight::NORMAL}>"Yearly ($99.99/year)"</FieldLabel>
                    </RadioGroupItem>
                    <RadioGroupItem value="lifetime" gap_2>
                        <FieldLabel font_weight={FontWeight::NORMAL}>"Lifetime ($299.99)"</FieldLabel>
                    </RadioGroupItem>
                </RadioGroup>
            </FieldSet>
        }
    }
}
