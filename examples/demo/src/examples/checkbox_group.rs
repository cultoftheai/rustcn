use gpui::{Context, FontWeight, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [&str; 4] = [
    "Hard disks",
    "External disks",
    "CDs, DVDs, and iPods",
    "Connected servers",
];

pub struct CheckboxGroup {
    checked: [bool; 4],
}

impl CheckboxGroup {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            checked: [true, true, false, false],
        }
    }

    fn item(&self, ix: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <Field orientation={FieldOrientation::Horizontal}>
                <Checkbox
                    id={("finder-checkbox", ix)}
                    checked={self.checked[ix]}
                    on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                        this.checked[ix] = checked;
                        cx.notify();
                    })}
                />
                <FieldLabel
                    id={("finder-label", ix)}
                    font_weight={FontWeight::NORMAL}
                    on_click={move |_, _, cx| label.update(cx, |this, cx| {
                        this.checked[ix] = !this.checked[ix];
                        cx.notify();
                    })}
                >
                    {ITEMS[ix]}
                </FieldLabel>
            </Field>
        }
    }
}

impl Render for CheckboxGroup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <FieldSet>
                <FieldLegend variant={FieldLegendVariant::Label}>
                    "Show these items on the desktop:"
                </FieldLegend>
                <FieldDescription>"Select the items you want to show on the desktop."</FieldDescription>
                <FieldGroup gap_3>
                    for ix in 0..ITEMS.len() {
                        {self.item(ix, cx)}
                    }
                </FieldGroup>
            </FieldSet>
        }
    }
}
