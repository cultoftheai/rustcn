use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_fieldgroup(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_5 w_full max_w={px(320.)}>
            <div flex flex_col gap_2 w_full>
                <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                    "Name"
                </div>
                <Input placeholder="Jordan Lee" />
            </div>
            <div flex flex_col gap_2 w_full>
                <div flex items_center gap_2 w_full text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                    "Email"
                </div>
                <Input placeholder="name@example.com" />
                <div text_size={cx.theme().text_sm} line_height={px(21.)} text_color={cx.theme().muted_foreground}>
                    "We'll send updates to this address."
                </div>
            </div>
            <div flex flex_row items_center gap_2 w_full>
                <Button variant={ButtonVariant::Outline}>"Reset"</Button>
                <Button>"Submit"</Button>
            </div>
        </div>
    }
}
