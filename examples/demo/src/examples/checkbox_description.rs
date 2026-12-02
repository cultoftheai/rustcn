use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CheckboxDescription {
    checked: bool,
}

impl CheckboxDescription {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { checked: true }
    }
}

impl Render for CheckboxDescription {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <FieldGroup w={px(288.)}>
                <Field orientation={FieldOrientation::Horizontal}>
                    <Checkbox
                        id="terms-checkbox-desc"
                        checked={self.checked}
                        on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        })}
                    />
                    <FieldContent>
                        <FieldLabel on_click={move |_, _, cx| label.update(cx, |this, cx| {
                            this.checked = !this.checked;
                            cx.notify();
                        })}>
                            "Accept terms and conditions"
                        </FieldLabel>
                        <FieldDescription>
                            "By clicking this checkbox, you agree to the terms and conditions."
                        </FieldDescription>
                    </FieldContent>
                </Field>
            </FieldGroup>
        }
    }
}
