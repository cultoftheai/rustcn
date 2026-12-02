use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_icon() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_6 w_full max_w={px(384.)}>
            <InputGroup>
                <InputGroupInput placeholder="Search..." />
                <InputGroupAddon>{Icon::new(IconName::Search)}</InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Enter your email" />
                <InputGroupAddon>{Icon::new(IconName::Mail)}</InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Card number" />
                <InputGroupAddon>{Icon::new(IconName::CreditCard)}</InputGroupAddon>
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    {Icon::new(IconName::Check)}
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupInput placeholder="Card number" />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    {Icon::new(IconName::Star)}
                    {Icon::new(IconName::Info)}
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
