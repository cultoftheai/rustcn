use gpui::{Context, Entity, Focusable, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldFieldset {
    street: Entity<InputState>,
    city: Entity<InputState>,
    zip: Entity<InputState>,
}

impl FieldFieldset {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            street: cx.new(InputState::new),
            city: cx.new(InputState::new),
            zip: cx.new(InputState::new),
        }
    }
}

impl Render for FieldFieldset {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let street = self.street.clone();
        let city = self.city.clone();
        let zip = self.zip.clone();
        markup! {
            <FieldSet w_full max_w={px(384.)}>
                <FieldLegend>"Address Information"</FieldLegend>
                <FieldDescription>"We need your address to deliver your order."</FieldDescription>
                <FieldGroup>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&street.focus_handle(cx))}>
                            "Street Address"
                        </FieldLabel>
                        <Input state={&self.street} placeholder="123 Main St" />
                    </Field>
                    <div flex gap_4 w_full>
                        <Field flex_1 min_w_0>
                            <FieldLabel on_click={move |_, window, cx| window.focus(&city.focus_handle(cx))}>
                                "City"
                            </FieldLabel>
                            <Input state={&self.city} placeholder="New York" />
                        </Field>
                        <Field flex_1 min_w_0>
                            <FieldLabel on_click={move |_, window, cx| window.focus(&zip.focus_handle(cx))}>
                                "Postal Code"
                            </FieldLabel>
                            <Input state={&self.zip} placeholder="90502" />
                        </Field>
                    </div>
                </FieldGroup>
            </FieldSet>
        }
    }
}
