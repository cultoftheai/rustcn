use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldSwitch {
    checked: bool,
}

impl FieldSwitch {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { checked: false }
    }
}

impl Render for FieldSwitch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = cx.entity();
        let entity = cx.entity();
        markup! {
            <Field orientation={FieldOrientation::Horizontal} w_auto>
                <FieldLabel on_click={move |_, _, cx| label.update(cx, |this, cx| {
                    this.checked = !this.checked;
                    cx.notify();
                })}>
                    "Multi-factor authentication"
                </FieldLabel>
                <Switch
                    checked={self.checked}
                    on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                        this.checked = checked;
                        cx.notify();
                    })}
                />
            </Field>
        }
    }
}
