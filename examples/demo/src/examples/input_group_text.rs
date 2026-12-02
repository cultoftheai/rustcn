use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_text(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_6 w_full max_w={px(384.)}>
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"$"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput placeholder="0.00" />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <InputGroupText>"USD"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupAddon>
                    <InputGroupText>"https://"</InputGroupText>
                </InputGroupAddon>
                <InputGroupInput placeholder="example.com" pl_0p5 />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <InputGroupText>".com"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Enter your username" />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <InputGroupText>"@company.com"</InputGroupText>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupTextarea placeholder="Enter your message" />
                <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                    <InputGroupText text_size={cx.theme().text_xs} line_height={px(16.)}>
                        "120 characters left"
                    </InputGroupText>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
