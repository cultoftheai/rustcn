use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn separator_demo(cx: &App) -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(384.)} flex_col gap_4 text_size={cx.theme().text_sm} line_height={px(20.)}>
            <div flex flex_col gap_1p5>
                <div line_height={relative(1.)} font_weight={FontWeight::MEDIUM}>"shadcn/ui"</div>
                <div text_color={cx.theme().muted_foreground}>
                    "The Foundation for your Design System"
                </div>
            </div>
            <Separator />
            <div>
                "A set of beautifully designed components that you can customize, extend, and build on."
            </div>
        </div>
    }
}
