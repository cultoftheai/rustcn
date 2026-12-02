use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const WEIGHTS: [(&str, &str, FontWeight); 4] = [
    ("light", "Light", FontWeight::LIGHT),
    ("normal", "Normal", FontWeight::NORMAL),
    ("medium", "Medium", FontWeight::MEDIUM),
    ("bold", "Bold", FontWeight::BOLD),
];

pub struct ToggleGroupFontWeightSelector {
    weight: SharedString,
}

impl ToggleGroupFontWeightSelector {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            weight: "normal".into(),
        }
    }
}

impl Render for ToggleGroupFontWeightSelector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        markup! {
            <div flex flex_col gap_2 w_full max_w={px(320.)}>
                <Label w_full>"Font Weight"</Label>
                <ToggleGroup
                    w_full
                    variant={ToggleVariant::Outline}
                    spacing={px(8.)}
                    size={ToggleSize::Large}
                    value={[self.weight.clone()]}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        if let Some(weight) = value.first() {
                            this.weight = weight.clone();
                            cx.notify();
                        }
                    })}
                >
                    for (value, label, weight) in WEIGHTS {
                        <ToggleGroupItem
                            value={value}
                            size_16
                            flex_col
                            items_center
                            justify_center
                            rounded={theme.radius_xl}
                        >
                            <div text_size={theme.text_2xl} line_height={relative(1.)} font_weight={weight}>
                                "Aa"
                            </div>
                            <div text_size={theme.text_xs} text_color={theme.muted_foreground}>
                                {label}
                            </div>
                        </ToggleGroupItem>
                    }
                </ToggleGroup>
                <div
                    w_full
                    flex
                    flex_wrap
                    items_center
                    gap_1
                    text_size={theme.text_sm}
                    line_height={px(21.)}
                    text_color={theme.muted_foreground}
                >
                    "Use"
                    <div
                        rounded={theme.radius_md}
                        bg={theme.muted}
                        px_1
                        py_0p5
                        font_family={theme.font_mono.clone()}
                    >
                        {format!("font-{}", self.weight)}
                    </div>
                    "to set the font weight."
                </div>
            </div>
        }
    }
}
