use gpui::{Context, Entity, Focusable, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TextareaInvalid {
    message: Entity<TextareaState>,
}

impl TextareaInvalid {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            message: cx.new(TextareaState::new),
        }
    }
}

impl Render for TextareaInvalid {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let message = self.message.clone();
        markup! {
            <Field invalid=true max_w={px(320.)}>
                <FieldLabel on_click={move |_, window, cx| window.focus(&message.focus_handle(cx))}>
                    "Message"
                </FieldLabel>
                <Textarea state={&self.message} placeholder="Type your message here." invalid=true />
                <FieldDescription>"Please enter a valid message."</FieldDescription>
            </Field>
        }
    }
}
