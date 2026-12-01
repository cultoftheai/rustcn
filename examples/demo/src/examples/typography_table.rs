use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_table(cx: &App) -> impl IntoElement {
    markup! {
        <div my_6 w_full flex flex_col text_size={cx.theme().text_base} line_height={px(24.)}>
            <div flex w_full>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 font_weight={FontWeight::BOLD}>"King's Treasury"</div>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1 font_weight={FontWeight::BOLD}>"People's happiness"</div>
            </div>
            <div flex w_full>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1>"Empty"</div>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1>"Overflowing"</div>
            </div>
            <div flex w_full bg={cx.theme().muted}>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1>"Modest"</div>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1>"Satisfied"</div>
            </div>
            <div flex w_full>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_b_1>"Full"</div>
                <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1 border_b_1>"Ecstatic"</div>
            </div>
        </div>
    }
}
