use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupDescription {
    value: SharedString,
}

impl RadioGroupDescription {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "comfortable".into(),
        }
    }
}

impl Render for RadioGroupDescription {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        markup! {
            <RadioGroup
                w_auto
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <RadioGroupItem value="default" gap_2 items_start>
                    <div flex flex_col flex_1 gap_0p5>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::MEDIUM}
                            line_height={relative(1.375)}
                        >
                            "Default"
                        </div>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::NORMAL}
                            line_height={px(21.)}
                            text_color={theme.muted_foreground}
                        >
                            "Standard spacing for most use cases."
                        </div>
                    </div>
                </RadioGroupItem>
                <RadioGroupItem value="comfortable" gap_2 items_start>
                    <div flex flex_col flex_1 gap_0p5>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::MEDIUM}
                            line_height={relative(1.375)}
                        >
                            "Comfortable"
                        </div>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::NORMAL}
                            line_height={px(21.)}
                            text_color={theme.muted_foreground}
                        >
                            "More space between elements."
                        </div>
                    </div>
                </RadioGroupItem>
                <RadioGroupItem value="compact" gap_2 items_start>
                    <div flex flex_col flex_1 gap_0p5>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::MEDIUM}
                            line_height={relative(1.375)}
                        >
                            "Compact"
                        </div>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::NORMAL}
                            line_height={px(21.)}
                            text_color={theme.muted_foreground}
                        >
                            "Minimal spacing for dense layouts."
                        </div>
                    </div>
                </RadioGroupItem>
            </RadioGroup>
        }
    }
}
