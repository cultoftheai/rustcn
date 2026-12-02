use gpui::{
    Context, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative,
    transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SwitchChoiceCard {
    checked: [bool; 2],
}

impl SwitchChoiceCard {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            checked: [false, true],
        }
    }

    fn card(
        &self,
        ix: usize,
        title: &'static str,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let checked = self.checked[ix];
        let (background, border) = match (checked, theme.mode()) {
            (false, _) => (transparent_black(), theme.border),
            (true, ThemeMode::Light) => (theme.primary.opacity(0.05), theme.primary.opacity(0.3)),
            (true, ThemeMode::Dark) => (theme.primary.opacity(0.1), theme.primary.opacity(0.2)),
        };
        let hover = if checked {
            background
        } else {
            theme.muted.opacity(0.5)
        };
        let card = cx.entity();
        let entity = cx.entity();
        markup! {
            <div
                id={("switch-card", ix)}
                w_full
                rounded={theme.radius_lg}
                border_1
                border_color={border}
                bg={background}
                hover={move |style| style.bg(hover)}
                p_2p5
                on_click={move |_, _, cx| card.update(cx, |this, cx| {
                    this.checked[ix] = !this.checked[ix];
                    cx.notify();
                })}
            >
                <div flex items_start gap_2 w_full>
                    <div flex flex_col flex_1 min_w_0 gap_0p5>
                        <div flex items_center gap_2 text_size={theme.text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                            {SharedString::from(title)}
                        </div>
                        <div text_size={theme.text_sm} line_height={px(21.)} text_color={theme.muted_foreground}>
                            {SharedString::from(description)}
                        </div>
                    </div>
                    <Switch
                        id={("switch-card-switch", ix)}
                        checked={checked}
                        on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                            this.checked[ix] = checked;
                            cx.notify();
                        })}
                    />
                </div>
            </div>
        }
    }
}

impl Render for SwitchChoiceCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div flex flex_col gap_5 w_full max_w={px(384.)}>
                {self.card(
                    0,
                    "Share across devices",
                    "Focus is shared across devices, and turns off when you leave the app.",
                    cx,
                )}
                {self.card(
                    1,
                    "Enable notifications",
                    "Receive notifications when focus mode is enabled or disabled.",
                    cx,
                )}
            </div>
        }
    }
}
