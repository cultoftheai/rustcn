use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn checkbox_disabled() -> impl IntoElement {
    markup! {
        <FieldGroup w={px(224.)}>
            <Field orientation={FieldOrientation::Horizontal} disabled=true>
                <Checkbox id="toggle-checkbox-disabled" disabled=true />
                <FieldLabel>"Enable notifications"</FieldLabel>
            </Field>
        </FieldGroup>
    }
}
