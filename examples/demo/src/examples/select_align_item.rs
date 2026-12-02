use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SelectAlignItem {
    align: bool,
    value: Option<SharedString>,
}

impl SelectAlignItem {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            align: true,
            value: Some("banana".into()),
        }
    }
}

impl Render for SelectAlignItem {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = cx.entity();
        let switch = cx.entity();
        let select = cx.entity();
        markup! {
            <div flex flex_col gap_5 w_full max_w={px(320.)}>
                <div flex items_start gap_2 w_full>
                    <div flex flex_col flex_1 min_w_0 gap_0p5>
                        <Label
                            line_height={relative(1.375)}
                            on_click={move |_, _, cx| label.update(cx, |this, cx| {
                                this.align = !this.align;
                                cx.notify();
                            })}
                        >
                            "Align Item"
                        </Label>
                        <div text_size={cx.theme().text_sm} line_height={px(21.)} text_color={cx.theme().muted_foreground}>
                            "Toggle to align the item with the trigger."
                        </div>
                    </div>
                    <Switch
                        id="align-item"
                        checked={self.align}
                        on_change={move |checked, _, cx| switch.update(cx, |this, cx| {
                            this.align = checked;
                            cx.notify();
                        })}
                    />
                </div>
                <Select
                    value={self.value.clone()}
                    on_change={move |value, _, cx| select.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                    trigger=<SelectTrigger w_full />
                >
                    <SelectContent align_item_with_trigger={self.align}>
                        <SelectGroup>
                            <SelectItem>"Select a fruit"</SelectItem>
                            <SelectItem value="apple">"Apple"</SelectItem>
                            <SelectItem value="banana">"Banana"</SelectItem>
                            <SelectItem value="blueberry">"Blueberry"</SelectItem>
                            <SelectItem value="grapes">"Grapes"</SelectItem>
                            <SelectItem value="pineapple">"Pineapple"</SelectItem>
                        </SelectGroup>
                    </SelectContent>
                </Select>
            </div>
        }
    }
}
