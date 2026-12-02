use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_input_group() -> impl IntoElement {
    markup! {
        <Field max_w={px(320.)}>
            <FieldLabel>"Website URL"</FieldLabel>
            <InputGroup>
                <InputGroupInput placeholder="example.com" />
                <InputGroupAddon>
                    <InputGroupText>"https://"</InputGroupText>
                </InputGroupAddon>
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    {Icon::new(IconName::Info)}
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
