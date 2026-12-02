use gpui::{Context, Entity, Focusable, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TextareaField {
    message: Entity<TextareaState>,
}

impl TextareaField {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            message: cx.new(TextareaState::new),
        }
    }
}

impl Render for TextareaField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let message = self.message.clone();
        markup! {
            <Field max_w={px(320.)}>
                <FieldLabel on_click={move |_, window, cx| window.focus(&message.focus_handle(cx))}>
                    "Message"
                </FieldLabel>
                <FieldDescription>"Enter your message below."</FieldDescription>
                <Textarea state={&self.message} placeholder="Type your message here." />
            </Field>
        }
    }
}
