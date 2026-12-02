use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_inline_start() -> impl IntoElement {
    markup! {
        <Field max_w={px(384.)}>
            <FieldLabel>"Input"</FieldLabel>
            <InputGroup>
                <InputGroupInput placeholder="Search..." />
                <InputGroupAddon align={InputGroupAddonAlign::InlineStart}>
                    {Icon::new(IconName::Search)}
                </InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Icon positioned at the start."</FieldDescription>
        </Field>
    }
}
