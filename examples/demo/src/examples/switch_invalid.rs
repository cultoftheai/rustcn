use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SwitchInvalid {
    checked: bool,
}

impl SwitchInvalid {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { checked: false }
    }
}

impl Render for SwitchInvalid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <div flex items_start gap_2 w_full max_w={px(384.)} text_color={cx.theme().destructive}>
                <div flex flex_col flex_1 min_w_0 gap_0p5>
                    <Label
                        line_height={relative(1.375)}
                        on_click={move |_, _, cx| label.update(cx, |this, cx| {
                            this.checked = !this.checked;
                            cx.notify();
                        })}
                    >
                        "Accept terms and conditions"
                    </Label>
                    <div text_size={cx.theme().text_sm} line_height={px(21.)} text_color={cx.theme().muted_foreground}>
                        "You must accept the terms and conditions to continue."
                    </div>
                </div>
                <Switch
                    id="switch-terms"
                    invalid=true
                    checked={self.checked}
                    on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                        this.checked = checked;
                        cx.notify();
                    })}
                />
            </div>
        }
    }
}
