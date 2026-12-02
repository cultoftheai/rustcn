use gpui::{App, ClickEvent, Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CheckboxDemo {
    checked: [bool; 4],
}

impl CheckboxDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            checked: [false, true, false, false],
        }
    }

    fn set(
        &self,
        ix: usize,
        cx: &mut Context<Self>,
    ) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let entity = cx.entity();
        move |checked, _, cx| {
            entity.update(cx, |this, cx| {
                this.checked[ix] = checked;
                cx.notify();
            })
        }
    }

    fn toggle(
        &self,
        ix: usize,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let entity = cx.entity();
        move |_, _, cx| {
            entity.update(cx, |this, cx| {
                this.checked[ix] = !this.checked[ix];
                cx.notify();
            })
        }
    }
}

impl Render for CheckboxDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <FieldGroup max_w={px(384.)}>
                <Field orientation={FieldOrientation::Horizontal}>
                    <Checkbox id="terms-checkbox" checked={self.checked[0]} on_change={self.set(0, cx)} />
                    <Label on_click={self.toggle(0, cx)}>"Accept terms and conditions"</Label>
                </Field>
                <Field orientation={FieldOrientation::Horizontal}>
                    <Checkbox id="terms-checkbox-2" checked={self.checked[1]} on_change={self.set(1, cx)} />
                    <FieldContent>
                        <FieldLabel on_click={self.toggle(1, cx)}>"Accept terms and conditions"</FieldLabel>
                        <FieldDescription>"By clicking this checkbox, you agree to the terms."</FieldDescription>
                    </FieldContent>
                </Field>
                <Field orientation={FieldOrientation::Horizontal} disabled=true>
                    <Checkbox id="toggle-checkbox" disabled=true />
                    <FieldLabel>"Enable notifications"</FieldLabel>
                </Field>
                <FieldLabel checked={self.checked[3]} on_click={self.toggle(3, cx)}>
                    <Field orientation={FieldOrientation::Horizontal}>
                        <Checkbox id="toggle-checkbox-2" checked={self.checked[3]} />
                        <FieldContent>
                            <FieldTitle>"Enable notifications"</FieldTitle>
                            <FieldDescription>"You can enable or disable notifications at any time."</FieldDescription>
                        </FieldContent>
                    </Field>
                </FieldLabel>
            </FieldGroup>
        }
    }
}
