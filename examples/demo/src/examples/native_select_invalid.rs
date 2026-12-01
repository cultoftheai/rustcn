use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct NativeSelectInvalid {
    value: SharedString,
}

impl NativeSelectInvalid {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: SharedString::default(),
        }
    }
}

impl Render for NativeSelectInvalid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <NativeSelect
                invalid=true
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <NativeSelectOption value="">"Error state"</NativeSelectOption>
                <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
                <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
                <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
            </NativeSelect>
        }
    }
}
