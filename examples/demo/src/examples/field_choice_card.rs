use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldChoiceCard {
    value: SharedString,
}

impl FieldChoiceCard {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "kubernetes".into(),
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

impl Render for FieldChoiceCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <FieldGroup w_full max_w={px(320.)}>
                <FieldSet>
                    <FieldLegend variant={FieldLegendVariant::Label}>"Compute Environment"</FieldLegend>
                    <FieldDescription>"Select the compute environment for your cluster."</FieldDescription>
                    <div flex flex_col gap_2 w_full mt={px(-4.)}>
                        {self.card("kubernetes", "Kubernetes", "Run GPU workloads on a K8s cluster.", cx)}
                        {self.card("vm", "Virtual Machine", "Access a cluster to run GPU workloads.", cx)}
                    </div>
                </FieldSet>
            </FieldGroup>
        }
    }
}
