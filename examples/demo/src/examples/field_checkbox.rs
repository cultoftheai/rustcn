use gpui::{Context, FontWeight, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ITEMS: [&str; 4] = [
    "Hard disks",
    "External disks",
    "CDs, DVDs, and iPods",
    "Connected servers",
];

pub struct FieldCheckbox {
    checked: [bool; 5],
}

impl FieldCheckbox {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            checked: [false, false, false, false, true],
        }
    }

    fn checkbox(&self, ix: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Checkbox
                id={("finder-checkbox", ix)}
                checked={self.checked[ix]}
                on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                    this.checked[ix] = checked;
                    cx.notify();
                })}
            />
        }
    }

    fn label(&self, ix: usize, text: &'static str, cx: &mut Context<Self>) -> FieldLabel {
        let entity = cx.entity();
        markup! {
            <FieldLabel
                id={("finder-label", ix)}
                on_click={move |_, _, cx| entity.update(cx, |this, cx| {
                    this.checked[ix] = !this.checked[ix];
                    cx.notify();
                })}
            >
                {text}
            </FieldLabel>
        }
    }
}

impl Render for FieldCheckbox {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <FieldGroup w={px(320.)}>
                <FieldSet>
                    <FieldLegend variant={FieldLegendVariant::Label}>
                        "Show these items on the desktop"
                    </FieldLegend>
                    <FieldDescription>"Select the items you want to show on the desktop."</FieldDescription>
                    <FieldGroup gap_3>
                        for (ix, item) in ITEMS.into_iter().enumerate() {
                            <Field orientation={FieldOrientation::Horizontal}>
                                {self.checkbox(ix, cx)}
                                {self.label(ix, item, cx).font_weight(FontWeight::NORMAL)}
                            </Field>
                        }
                    </FieldGroup>
                </FieldSet>
                <FieldSeparator />
                <Field orientation={FieldOrientation::Horizontal}>
                    {self.checkbox(4, cx)}
                    <FieldContent>
                        {self.label(4, "Sync Desktop & Documents folders", cx)}
                        <FieldDescription>
                            "Your Desktop & Documents folders are being synced with iCloud Drive. You can access them from other devices."
                        </FieldDescription>
                    </FieldContent>
                </Field>
            </FieldGroup>
        }
    }
}
