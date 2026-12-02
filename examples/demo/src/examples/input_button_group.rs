use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_button_group(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2 w_full max_w={px(320.)}>
            <div text_size={cx.theme().text_sm} line_height={relative(1.375)} font_weight={FontWeight::MEDIUM}>
                "Search"
            </div>
            <ButtonGroup w_full>
                <Input placeholder="Type to search..." />
                <Button variant={ButtonVariant::Outline}>"Search"</Button>
            </ButtonGroup>
        </div>
    }
}
