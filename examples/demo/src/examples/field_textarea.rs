use gpui::{Context, Entity, Focusable, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldTextarea {
    feedback: Entity<TextareaState>,
}

impl FieldTextarea {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            feedback: cx.new(TextareaState::new),
        }
    }
}

impl Render for FieldTextarea {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let feedback = self.feedback.clone();
        markup! {
            <FieldSet w_full max_w={px(320.)}>
                <FieldGroup>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&feedback.focus_handle(cx))}>
                            "Feedback"
                        </FieldLabel>
                        <Textarea state={&self.feedback} placeholder="Your feedback helps us improve..." />
                        <FieldDescription>"Share your thoughts about our service."</FieldDescription>
                    </Field>
                </FieldGroup>
            </FieldSet>
        }
    }
}
