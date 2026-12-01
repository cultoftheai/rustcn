use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct NativeSelectDemo {
    value: SharedString,
}

impl NativeSelectDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: SharedString::default(),
        }
    }
}

impl Render for NativeSelectDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <NativeSelect
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <NativeSelectOption value="">"Select status"</NativeSelectOption>
                <NativeSelectOption value="todo">"Todo"</NativeSelectOption>
                <NativeSelectOption value="in-progress">"In Progress"</NativeSelectOption>
                <NativeSelectOption value="done">"Done"</NativeSelectOption>
                <NativeSelectOption value="cancelled">"Cancelled"</NativeSelectOption>
            </NativeSelect>
        }
    }
}
