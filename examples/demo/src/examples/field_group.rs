use gpui::{
    Context, FontWeight, HighlightStyle, IntoElement, Render, StyledText, UnderlineStyle, Window,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldGroupExample {
    checked: [bool; 3],
}

impl FieldGroupExample {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            checked: [true, false, false],
        }
    }

    fn notification(
        &self,
        ix: usize,
        id: &'static str,
        text: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <Field orientation={FieldOrientation::Horizontal}>
                <Checkbox
                    id={id}
                    checked={self.checked[ix]}
                    on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                        this.checked[ix] = checked;
                        cx.notify();
                    })}
                />
                <FieldLabel
                    id={("notification-label", ix)}
                    font_weight={FontWeight::NORMAL}
                    on_click={move |_, _, cx| label.update(cx, |this, cx| {
                        this.checked[ix] = !this.checked[ix];
                        cx.notify();
                    })}
                >
                    {text}
                </FieldLabel>
            </Field>
        }
    }
}

impl Render for FieldGroupExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tasks =
            StyledText::new("Get notified when tasks you've created have updates. Manage tasks")
                .with_highlights([(
                    53..65,
                    HighlightStyle {
                        underline: Some(UnderlineStyle {
                            thickness: px(1.),
                            color: None,
                            wavy: false,
                        }),
                        ..Default::default()
                    },
                )]);
        markup! {
            <FieldGroup w={px(320.)}>
                <FieldSet>
                    <FieldLabel>"Responses"</FieldLabel>
                    <FieldDescription mt={px(-4.)}>
                        "Get notified when ChatGPT responds to requests that take time, like research or image generation."
                    </FieldDescription>
                    <FieldGroup gap_3 mt={px(-4.)}>
                        <Field orientation={FieldOrientation::Horizontal}>
                            <Checkbox id="push" checked={self.checked[0]} disabled=true />
                            <FieldLabel font_weight={FontWeight::NORMAL}>"Push notifications"</FieldLabel>
                        </Field>
                    </FieldGroup>
                </FieldSet>
                <FieldSeparator />
                <FieldSet>
                    <FieldLabel>"Tasks"</FieldLabel>
                    <FieldDescription mt={px(-4.)}>{tasks}</FieldDescription>
                    <FieldGroup gap_3 mt={px(-4.)}>
                        {self.notification(1, "push-tasks", "Push notifications", cx)}
                        {self.notification(2, "email-tasks", "Email notifications", cx)}
                    </FieldGroup>
                </FieldSet>
            </FieldGroup>
        }
    }
}
