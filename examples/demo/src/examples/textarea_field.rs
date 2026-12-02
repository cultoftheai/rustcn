use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn textarea_field(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2 w_full max_w={px(320.)}>
            <div
                flex
                items_center
                gap_2
                w_full
                text_size={cx.theme().text_sm}
                line_height={relative(1.375)}
                font_weight={FontWeight::MEDIUM}
            >
                "Message"
            </div>
            <div
                mt={px(-4.)}
                text_size={cx.theme().text_sm}
                line_height={px(21.)}
                text_color={cx.theme().muted_foreground}
            >
                "Enter your message below."
            </div>
            <Textarea placeholder="Type your message here." />
        </div>
    }
}
