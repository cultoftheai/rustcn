use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SelectInvalid {
    value: Option<SharedString>,
}

impl SelectInvalid {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: None }
    }
}

impl Render for SelectInvalid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div flex flex_col gap_2 w_full max_w={px(192.)} text_color={cx.theme().destructive}>
                <Label>"Fruit"</Label>
                <Select
                    value={self.value.clone()}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                    trigger=<SelectTrigger w_full invalid=true />
                >
                    <SelectContent>
                        <SelectGroup>
                            <SelectItem>"Select a fruit"</SelectItem>
                            <SelectItem value="apple">"Apple"</SelectItem>
                            <SelectItem value="banana">"Banana"</SelectItem>
                            <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        </SelectGroup>
                    </SelectContent>
                </Select>
                <div text_size={cx.theme().text_sm}>"Please select a fruit."</div>
            </div>
        }
    }
}
