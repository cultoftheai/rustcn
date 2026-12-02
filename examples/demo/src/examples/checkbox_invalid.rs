use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CheckboxInvalid {
    checked: bool,
}

impl CheckboxInvalid {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { checked: false }
    }
}

impl Render for CheckboxInvalid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <FieldGroup w={px(224.)}>
                <Field orientation={FieldOrientation::Horizontal} invalid=true>
                    <Checkbox
                        id="terms-checkbox-invalid"
                        invalid=true
                        checked={self.checked}
                        on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        })}
                    />
                    <FieldLabel on_click={move |_, _, cx| label.update(cx, |this, cx| {
                        this.checked = !this.checked;
                        cx.notify();
                    })}>
                        "Accept terms and conditions"
                    </FieldLabel>
                </Field>
            </FieldGroup>
        }
    }
}
