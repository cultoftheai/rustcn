use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupChoiceCard {
    value: SharedString,
}

impl RadioGroupChoiceCard {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "plus".into(),
        }
    }

    fn card(
        &self,
        value: &'static str,
        title: &'static str,
        description: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <FieldLabel
                id={value}
                checked={self.value == value}
                on_click={move |_, _, cx| entity.update(cx, |this, cx| {
                    this.value = value.into();
                    cx.notify();
                })}
            >
                <Field orientation={FieldOrientation::Horizontal}>
                    <FieldContent>
                        <FieldTitle>{title}</FieldTitle>
                        <FieldDescription>{description}</FieldDescription>
                    </FieldContent>
                    <RadioGroup w_auto value={self.value.clone()}>
                        <RadioGroupItem value={value} />
                    </RadioGroup>
                </Field>
            </FieldLabel>
        }
    }
}

impl Render for RadioGroupChoiceCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div flex flex_col gap_2 w_full max_w={px(384.)}>
                {self.card("plus", "Plus", "For individuals and small teams.", cx)}
                {self.card("pro", "Pro", "For growing businesses.", cx)}
                {self.card("enterprise", "Enterprise", "For large teams and enterprises.", cx)}
            </div>
        }
    }
}
