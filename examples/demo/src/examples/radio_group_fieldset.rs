use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative,
};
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
        let theme = cx.theme();
        markup! {
            <div flex flex_col w_full max_w={px(320.)}>
                <div text_size={theme.text_sm} font_weight={FontWeight::MEDIUM} line_height={relative(1.375)} mb_1p5>
                    "Subscription Plan"
                </div>
                <div flex flex_col gap_3>
                    <div
                        mt={px(-4.)}
                        text_size={theme.text_sm}
                        line_height={px(21.)}
                        text_color={theme.muted_foreground}
                    >
                        "Yearly and lifetime plans offer significant savings."
                    </div>
                    <RadioGroup
                        value={self.value.clone()}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                    >
                        <RadioGroupItem value="monthly" gap_2 font_weight={FontWeight::NORMAL} line_height={relative(1.375)}>
                            "Monthly ($9.99/month)"
                        </RadioGroupItem>
                        <RadioGroupItem value="yearly" gap_2 font_weight={FontWeight::NORMAL} line_height={relative(1.375)}>
                            "Yearly ($99.99/year)"
                        </RadioGroupItem>
                        <RadioGroupItem value="lifetime" gap_2 font_weight={FontWeight::NORMAL} line_height={relative(1.375)}>
                            "Lifetime ($299.99)"
                        </RadioGroupItem>
                    </RadioGroup>
                </div>
            </div>
        }
    }
}
