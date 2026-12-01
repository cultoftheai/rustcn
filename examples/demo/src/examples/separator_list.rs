use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn separator_list(cx: &App) -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(384.)} flex_col gap_2 text_size={cx.theme().text_sm} line_height={px(20.)}>
            <div flex items_center justify_between>
                <div>"Item 1"</div>
                <div text_color={cx.theme().muted_foreground}>"Value 1"</div>
            </div>
            <Separator />
            <div flex items_center justify_between>
                <div>"Item 2"</div>
                <div text_color={cx.theme().muted_foreground}>"Value 2"</div>
            </div>
            <Separator />
            <div flex items_center justify_between>
                <div>"Item 3"</div>
                <div text_color={cx.theme().muted_foreground}>"Value 3"</div>
            </div>
        </div>
    }
}
