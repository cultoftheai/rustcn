use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_block_end() -> impl IntoElement {
    markup! {
        <FieldGroup max_w={px(384.)}>
            <Field>
                <FieldLabel>"Input"</FieldLabel>
                <InputGroup>
                    <InputGroupInput placeholder="Enter amount" />
                    <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                        <InputGroupText>"USD"</InputGroupText>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Footer positioned below the input."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel>"Textarea"</FieldLabel>
                <InputGroup>
                    <InputGroupTextarea placeholder="Write a comment..." />
                    <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                        <InputGroupText flex_1>"0/280"</InputGroupText>
                        <InputGroupButton
                            variant={ButtonVariant::Primary}
                            size={InputGroupButtonSize::Small}
                        >
                            "Post"
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Footer positioned below the textarea."</FieldDescription>
            </Field>
        </FieldGroup>
    }
}
