use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn kbd_input_group() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_6 w_full max_w={px(320.)}>
            <InputGroup>
                <InputGroupInput placeholder="Search..." />
                <InputGroupAddon>{Icon::new(IconName::Search)}</InputGroupAddon>
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    <Kbd>"⌘"</Kbd>
                    <Kbd>"K"</Kbd>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
