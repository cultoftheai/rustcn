use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_grid(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_row gap_5 w_full max_w={px(384.)}>
            <div flex flex_col gap_2 flex_1 min_w_0>
                <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                    "First Name"
                </div>
                <Input placeholder="Jordan" />
            </div>
            <div flex flex_col gap_2 flex_1 min_w_0>
                <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                    "Last Name"
                </div>
                <Input placeholder="Lee" />
            </div>
        </div>
    }
}
