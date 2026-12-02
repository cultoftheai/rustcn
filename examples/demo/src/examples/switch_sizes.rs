use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SwitchSizes {
    checked: [bool; 2],
}

impl SwitchSizes {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            checked: [false, false],
        }
    }

    fn row(
        &self,
        ix: usize,
        size: SwitchSize,
        label: &'static str,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let entity = cx.entity();
        let toggle = cx.entity();
        markup! {
            <div flex items_center gap_2>
                <Switch
                    id={("switch-size", ix)}
                    size={size}
                    checked={self.checked[ix]}
                    on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                        this.checked[ix] = checked;
                        cx.notify();
                    })}
                />
                <Label
                    id={("switch-size-label", ix)}
                    line_height={relative(1.375)}
                    on_click={move |_, _, cx| toggle.update(cx, |this, cx| {
                        this.checked[ix] = !this.checked[ix];
                        cx.notify();
                    })}
                >
                    {SharedString::from(label)}
                </Label>
            </div>
        }
    }
}

impl Render for SwitchSizes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div flex flex_col gap_5 w_full max_w={px(160.)}>
                {self.row(0, SwitchSize::Small, "Small", cx)}
                {self.row(1, SwitchSize::Default, "Default", cx)}
            </div>
        }
    }
}
