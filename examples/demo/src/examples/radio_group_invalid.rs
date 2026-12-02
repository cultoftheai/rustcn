use gpui::{Context, FontWeight, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupInvalid {
    value: SharedString,
}

impl RadioGroupInvalid {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "email".into(),
        }
    }
}

impl Render for RadioGroupInvalid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        markup! {
            <FieldSet w_full max_w={px(320.)}>
                <FieldLegend variant={FieldLegendVariant::Label}>"Notification Preferences"</FieldLegend>
                <FieldDescription>"Choose how you want to receive notifications."</FieldDescription>
                <RadioGroup
                    value={self.value.clone()}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                >
                    <RadioGroupItem value="email" gap_2 invalid=true text_color={theme.destructive}>
                        <FieldLabel font_weight={FontWeight::NORMAL}>"Email only"</FieldLabel>
                    </RadioGroupItem>
                    <RadioGroupItem value="sms" gap_2 invalid=true text_color={theme.destructive}>
                        <FieldLabel font_weight={FontWeight::NORMAL}>"SMS only"</FieldLabel>
                    </RadioGroupItem>
                    <RadioGroupItem value="both" gap_2 invalid=true text_color={theme.destructive}>
                        <FieldLabel font_weight={FontWeight::NORMAL}>"Both Email & SMS"</FieldLabel>
                    </RadioGroupItem>
                </RadioGroup>
            </FieldSet>
        }
    }
}
