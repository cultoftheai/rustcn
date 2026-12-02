use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct RadioGroupDescription {
    value: SharedString,
}

impl RadioGroupDescription {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "comfortable".into(),
        }
    }
}

impl Render for RadioGroupDescription {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <RadioGroup
                w_auto
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <RadioGroupItem value="default" gap_2>
                    <FieldContent>
                        <FieldLabel>"Default"</FieldLabel>
                        <FieldDescription>"Standard spacing for most use cases."</FieldDescription>
                    </FieldContent>
                </RadioGroupItem>
                <RadioGroupItem value="comfortable" gap_2>
                    <FieldContent>
                        <FieldLabel>"Comfortable"</FieldLabel>
                        <FieldDescription>"More space between elements."</FieldDescription>
                    </FieldContent>
                </RadioGroupItem>
                <RadioGroupItem value="compact" gap_2>
                    <FieldContent>
                        <FieldLabel>"Compact"</FieldLabel>
                        <FieldDescription>"Minimal spacing for dense layouts."</FieldDescription>
                    </FieldContent>
                </RadioGroupItem>
            </RadioGroup>
        }
    }
}
