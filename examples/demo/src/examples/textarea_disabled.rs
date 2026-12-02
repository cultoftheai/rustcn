use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn textarea_disabled() -> impl IntoElement {
    markup! {
        <Field disabled=true max_w={px(320.)}>
            <FieldLabel>"Message"</FieldLabel>
            <Textarea placeholder="Type your message here." disabled=true />
        </Field>
    }
}
