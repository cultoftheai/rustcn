use gpui::{Context, Entity, Focusable, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldInput {
    username: Entity<InputState>,
    password: Entity<InputState>,
}

impl FieldInput {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            username: cx.new(InputState::new),
            password: cx.new(InputState::new),
        }
    }
}

impl Render for FieldInput {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let username = self.username.clone();
        let password = self.password.clone();
        markup! {
            <FieldSet w_full max_w={px(320.)}>
                <FieldGroup>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&username.focus_handle(cx))}>
                            "Username"
                        </FieldLabel>
                        <Input state={&self.username} placeholder="Max Leiter" />
                        <FieldDescription>"Choose a unique username for your account."</FieldDescription>
                    </Field>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&password.focus_handle(cx))}>
                            "Password"
                        </FieldLabel>
                        <FieldDescription>"Must be at least 8 characters long."</FieldDescription>
                        <Input state={&self.password} input_type={InputType::Password} placeholder="••••••••" />
                    </Field>
                </FieldGroup>
            </FieldSet>
        }
    }
}
