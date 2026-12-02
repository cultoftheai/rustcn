use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative,
};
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
            <div flex flex_col w_full max_w={px(320.)}>
                <div text_size={theme.text_sm} font_weight={FontWeight::MEDIUM} line_height={relative(1.375)} mb_1p5>
                    "Notification Preferences"
                </div>
                <div flex flex_col gap_3>
                    <div
                        mt={px(-4.)}
                        text_size={theme.text_sm}
                        line_height={px(21.)}
                        text_color={theme.muted_foreground}
                    >
                        "Choose how you want to receive notifications."
                    </div>
                    <RadioGroup
                        value={self.value.clone()}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                    >
                        <RadioGroupItem
                            value="email"
                            gap_2
                            font_weight={FontWeight::NORMAL} line_height={relative(1.375)}
                            invalid=true
                            text_color={theme.destructive}
                        >
                            "Email only"
                        </RadioGroupItem>
                        <RadioGroupItem
                            value="sms"
                            gap_2
                            font_weight={FontWeight::NORMAL} line_height={relative(1.375)}
                            invalid=true
                            text_color={theme.destructive}
                        >
                            "SMS only"
                        </RadioGroupItem>
                        <RadioGroupItem
                            value="both"
                            gap_2
                            font_weight={FontWeight::NORMAL} line_height={relative(1.375)}
                            invalid=true
                            text_color={theme.destructive}
                        >
                            "Both Email & SMS"
                        </RadioGroupItem>
                    </RadioGroup>
                </div>
            </div>
        }
    }
}
