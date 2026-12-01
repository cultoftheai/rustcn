use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_empty(cx: &App) -> impl IntoElement {
    markup! {
        <div
            flex
            w_full
            min_w_0
            flex_1
            flex_col
            items_center
            justify_center
            text_center
            gap_4
            rounded={cx.theme().radius_xl}
            p_6
        >
            <div flex w={px(384.)} max_w_full flex_col items_center gap_2>
                <div
                    mb_2
                    flex
                    size_8
                    flex_none
                    items_center
                    justify_center
                    rounded={cx.theme().radius_lg}
                    bg={cx.theme().muted}
                    text_color={cx.theme().foreground}
                >
                    <Spinner />
                </div>
                <div
                    text_size={cx.theme().text_sm}
                    line_height={px(20.)}
                    font_weight={FontWeight::MEDIUM}
                >
                    "Processing your request"
                </div>
                <div
                    w_full
                    text_size={cx.theme().text_sm}
                    line_height={relative(1.625)}
                    text_color={cx.theme().muted_foreground}
                >
                    "Please wait while we process your request. Do not refresh the page."
                </div>
            </div>
            <div
                flex
                w_full
                max_w={px(384.)}
                min_w_0
                flex_col
                items_center
                gap_2p5
                text_size={cx.theme().text_sm}
            >
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Cancel"</Button>
            </div>
        </div>
    }
}
