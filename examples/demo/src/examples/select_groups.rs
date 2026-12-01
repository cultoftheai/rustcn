use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SelectGroups {
    value: Option<SharedString>,
}

impl SelectGroups {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: None }
    }
}

impl Render for SelectGroups {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Select
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
                trigger=<SelectTrigger w_full max_w={px(192.)} placeholder="Select a fruit" />
            >
                <SelectContent>
                    <SelectGroup>
                        <SelectLabel>"Fruits"</SelectLabel>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Vegetables"</SelectLabel>
                        <SelectItem value="carrot">"Carrot"</SelectItem>
                        <SelectItem value="broccoli">"Broccoli"</SelectItem>
                        <SelectItem value="spinach">"Spinach"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        }
    }
}
