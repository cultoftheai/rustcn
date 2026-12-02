use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_inline_end() -> impl IntoElement {
    markup! {
        <Field max_w={px(384.)}>
            <FieldLabel>"Input"</FieldLabel>
            <InputGroup>
                <InputGroupInput input_type={InputType::Password} placeholder="Enter password" />
                <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                    {Icon::new(IconName::EyeOff)}
                </InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Icon positioned at the end."</FieldDescription>
        </Field>
    }
}
