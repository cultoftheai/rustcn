use gpui::{App, IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_group_block_start(cx: &App) -> impl IntoElement {
    markup! {
        <FieldGroup max_w={px(384.)}>
            <Field>
                <FieldLabel>"Input"</FieldLabel>
                <InputGroup>
                    <InputGroupInput placeholder="Enter your name" />
                    <InputGroupAddon align={InputGroupAddonAlign::BlockStart}>
                        <InputGroupText>"Full Name"</InputGroupText>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Header positioned above the input."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel>"Textarea"</FieldLabel>
                <InputGroup>
                    <InputGroupTextarea
                        placeholder="console.log('Hello, world!');"
                        font_family={cx.theme().font_mono.clone()}
                    />
                    <InputGroupAddon align={InputGroupAddonAlign::BlockStart}>
                        {Icon::new(IconName::FileCode)}
                        <InputGroupText font_family={cx.theme().font_mono.clone()} flex_1>"script.js"</InputGroupText>
                        <InputGroupButton size={InputGroupButtonSize::IconExtraSmall}>
                            {Icon::new(IconName::Copy)}
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
                <FieldDescription>"Header positioned above the textarea."</FieldDescription>
            </Field>
        </FieldGroup>
    }
}
