use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_disabled(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2 w_full max_w={px(320.)}>
            <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM} opacity={0.5}>
                "Email"
            </div>
            <Input placeholder="Email" disabled=true />
            <div text_size={cx.theme().text_sm} line_height={px(21.)} text_color={cx.theme().muted_foreground}>
                "This field is currently disabled."
            </div>
        </div>
    }
}
