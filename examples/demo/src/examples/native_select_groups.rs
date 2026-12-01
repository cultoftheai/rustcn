use gpui::{Context, IntoElement, Render, SharedString, Window};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct NativeSelectGroups {
    value: SharedString,
}

impl NativeSelectGroups {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: SharedString::default(),
        }
    }
}

impl Render for NativeSelectGroups {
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
                <NativeSelectOption value="">"Select department"</NativeSelectOption>
                <NativeSelectOptGroup label="Engineering">
                    <NativeSelectOption value="frontend">"Frontend"</NativeSelectOption>
                    <NativeSelectOption value="backend">"Backend"</NativeSelectOption>
                    <NativeSelectOption value="devops">"DevOps"</NativeSelectOption>
                </NativeSelectOptGroup>
                <NativeSelectOptGroup label="Sales">
                    <NativeSelectOption value="sales-rep">"Sales Rep"</NativeSelectOption>
                    <NativeSelectOption value="account-manager">"Account Manager"</NativeSelectOption>
                    <NativeSelectOption value="sales-director">"Sales Director"</NativeSelectOption>
                </NativeSelectOptGroup>
                <NativeSelectOptGroup label="Operations">
                    <NativeSelectOption value="support">"Customer Support"</NativeSelectOption>
                    <NativeSelectOption value="product-manager">"Product Manager"</NativeSelectOption>
                    <NativeSelectOption value="ops-manager">"Operations Manager"</NativeSelectOption>
                </NativeSelectOptGroup>
            </NativeSelect>
        }
    }
}
