use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_list(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col my_6 w_full text_size={cx.theme().text_base} line_height={px(24.)}>
            <div flex mt_2>
                <div w_6 flex_none flex justify_end pr_2>"•"</div>
                <div flex_1 min_w_0>"1st level of puns: 5 gold coins"</div>
            </div>
            <div flex mt_2>
                <div w_6 flex_none flex justify_end pr_2>"•"</div>
                <div flex_1 min_w_0>"2nd level of jokes: 10 gold coins"</div>
            </div>
            <div flex mt_2>
                <div w_6 flex_none flex justify_end pr_2>"•"</div>
                <div flex_1 min_w_0>"3rd level of one-liners : 20 gold coins"</div>
            </div>
        </div>
    }
}
