use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_textarea(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_4 w_full max_w={px(448.)}>
            <InputGroup>
                <InputGroupTextarea placeholder="console.log('Hello, world!');" min_h={px(200.)} />
                <InputGroupAddon align={InputGroupAddonAlign::BlockEnd} border_t_1>
                    <InputGroupText flex_1>"Line 1, Column 1"</InputGroupText>
                    <InputGroupButton
                        variant={ButtonVariant::Primary}
                        size={InputGroupButtonSize::Small}
                    >
                        "Run"
                        {Icon::new(IconName::CornerDownLeft)}
                    </InputGroupButton>
                </InputGroupAddon>
                <InputGroupAddon align={InputGroupAddonAlign::BlockStart} border_b_1>
                    <InputGroupText
                        font_family={cx.theme().font_mono.clone()}
                        font_weight={FontWeight::MEDIUM}
                        flex_1
                    >
                        {Icon::new(IconName::FileCode)}
                        "script.js"
                    </InputGroupText>
                    <InputGroupButton size={InputGroupButtonSize::IconExtraSmall}>
                        {Icon::new(IconName::RefreshCw)}
                    </InputGroupButton>
                    <InputGroupButton size={InputGroupButtonSize::IconExtraSmall}>
                        {Icon::new(IconName::Copy)}
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
