use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_demo(cx: &App) -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(320.)} flex_col gap_4>
            <div
                flex
                w_full
                flex_wrap
                items_center
                rounded={px(16.)}
                border_1
                border_color={transparent_black()}
                bg={cx.theme().muted.opacity(0.5)}
                text_size={cx.theme().text_sm}
                line_height={px(20.)}
                gap_2p5
                px_3
                py_2p5
            >
                <div flex flex_none items_center justify_center gap_2>
                    <Spinner />
                </div>
                <div flex flex_1 min_w_0 flex_col gap_1>
                    <div
                        text_size={cx.theme().text_sm}
                        line_height={relative(1.375)}
                        font_weight={FontWeight::MEDIUM}
                        line_clamp={1}
                    >
                        "Processing payment..."
                    </div>
                </div>
                <div flex flex_none flex_col gap_1 justify_end>
                    <div text_size={cx.theme().text_sm}>"$100.00"</div>
                </div>
            </div>
        </div>
    }
}
