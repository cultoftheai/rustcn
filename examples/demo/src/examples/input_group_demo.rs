use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_demo() -> impl IntoElement {
    markup! {
        <InputGroup max_w={px(320.)}>
            <InputGroupInput placeholder="Search..." />
            <InputGroupAddon>{Icon::new(IconName::Search)}</InputGroupAddon>
            <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>"12 results"</InputGroupAddon>
        </InputGroup>
    }
}
