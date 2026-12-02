use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_kbd() -> impl IntoElement {
    markup! {
        <InputGroup max_w={px(384.)}>
            <InputGroupInput placeholder="Search..." />
            <InputGroupAddon>{Icon::new(IconName::Search)}</InputGroupAddon>
            <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                <Kbd>"⌘K"</Kbd>
            </InputGroupAddon>
        </InputGroup>
    }
}
