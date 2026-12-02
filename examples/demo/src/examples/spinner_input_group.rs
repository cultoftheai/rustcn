use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_input_group() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_4 w_full max_w={px(448.)}>
            <InputGroup>
                <InputGroupInput placeholder="Send a message..." disabled=true />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <Spinner />
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupTextarea placeholder="Send a message..." disabled=true />
                <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                    <Spinner />
                    <div flex_1>"Validating..."</div>
                    <InputGroupButton variant={ButtonVariant::Primary}>
                        {Icon::new(IconName::ArrowUp).size(px(14.))}
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
