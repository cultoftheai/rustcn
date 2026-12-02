use gpui::{
    Context, FontWeight, Hsla, IntoElement, Render, SharedString, Window, div, prelude::*, px,
    relative, transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupChoiceCard {
    value: SharedString,
}

impl RadioGroupChoiceCard {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "plus".into(),
        }
    }
}

impl Render for RadioGroupChoiceCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        let dark = theme.mode() == ThemeMode::Dark;
        let card = |value: &str| -> (Hsla, Hsla) {
            match (self.value == value, dark) {
                (false, _) => (transparent_black(), theme.border),
                (true, false) => (theme.primary.opacity(0.05), theme.primary.opacity(0.3)),
                (true, true) => (theme.primary.opacity(0.1), theme.primary.opacity(0.2)),
            }
        };
        markup! {
            <RadioGroup
                max_w={px(384.)}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <RadioGroupItem
                    value="plus"
                    flex_row_reverse
                    items_start
                    gap_2
                    p_2p5
                    border_1
                    rounded={theme.radius_lg}
                    bg={card("plus").0}
                    border_color={card("plus").1}
                >
                    <div flex flex_col flex_1 min_w_0 gap_0p5>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::MEDIUM}
                            line_height={relative(1.375)}
                        >
                            "Plus"
                        </div>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::NORMAL}
                            line_height={px(21.)}
                            text_color={theme.muted_foreground}
                        >
                            "For individuals and small teams."
                        </div>
                    </div>
                </RadioGroupItem>
                <RadioGroupItem
                    value="pro"
                    flex_row_reverse
                    items_start
                    gap_2
                    p_2p5
                    border_1
                    rounded={theme.radius_lg}
                    bg={card("pro").0}
                    border_color={card("pro").1}
                >
                    <div flex flex_col flex_1 min_w_0 gap_0p5>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::MEDIUM}
                            line_height={relative(1.375)}
                        >
                            "Pro"
                        </div>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::NORMAL}
                            line_height={px(21.)}
                            text_color={theme.muted_foreground}
                        >
                            "For growing businesses."
                        </div>
                    </div>
                </RadioGroupItem>
                <RadioGroupItem
                    value="enterprise"
                    flex_row_reverse
                    items_start
                    gap_2
                    p_2p5
                    border_1
                    rounded={theme.radius_lg}
                    bg={card("enterprise").0}
                    border_color={card("enterprise").1}
                >
                    <div flex flex_col flex_1 min_w_0 gap_0p5>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::MEDIUM}
                            line_height={relative(1.375)}
                        >
                            "Enterprise"
                        </div>
                        <div
                            text_size={theme.text_sm}
                            font_weight={FontWeight::NORMAL}
                            line_height={px(21.)}
                            text_color={theme.muted_foreground}
                        >
                            "For large teams and enterprises."
                        </div>
                    </div>
                </RadioGroupItem>
            </RadioGroup>
        }
    }
}
