use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct FieldSelect {
    value: Option<SharedString>,
}

impl FieldSelect {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { value: None }
    }
}

impl Render for FieldSelect {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Field max_w={px(320.)}>
                <FieldLabel>"Department"</FieldLabel>
                <Select
                    value={self.value.clone()}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.value = value;
                        cx.notify();
                    })}
                    trigger=<SelectTrigger w_full />
                >
                    <SelectContent>
                        <SelectGroup>
                            <SelectItem>"Choose department"</SelectItem>
                            <SelectItem value="engineering">"Engineering"</SelectItem>
                            <SelectItem value="design">"Design"</SelectItem>
                            <SelectItem value="marketing">"Marketing"</SelectItem>
                            <SelectItem value="sales">"Sales"</SelectItem>
                            <SelectItem value="support">"Customer Support"</SelectItem>
                            <SelectItem value="hr">"Human Resources"</SelectItem>
                            <SelectItem value="finance">"Finance"</SelectItem>
                            <SelectItem value="operations">"Operations"</SelectItem>
                        </SelectGroup>
                    </SelectContent>
                </Select>
                <FieldDescription>"Select your department or area of work."</FieldDescription>
            </Field>
        }
    }
}
