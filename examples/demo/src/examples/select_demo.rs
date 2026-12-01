use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SelectDemo {
    value: Option<SharedString>,
}

impl SelectDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: None }
    }
}

impl Render for SelectDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Select
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
                trigger=<SelectTrigger w_full max_w={px(192.)} />
            >
                <SelectContent>
                    <SelectGroup>
                        <SelectLabel>"Fruits"</SelectLabel>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        }
    }
}
