use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputForm {
    country: Option<SharedString>,
}

impl InputForm {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            country: Some("us".into()),
        }
    }
}

impl Render for InputForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div flex flex_col gap_5 w_full max_w={px(384.)}>
                <div flex flex_col gap_2 w_full>
                    <Label>"Name"</Label>
                    <Input placeholder="Evil Rabbit" />
                </div>
                <div flex flex_col gap_2 w_full>
                    <Label>"Email"</Label>
                    <Input placeholder="john@example.com" />
                    <div text_size={cx.theme().text_sm} line_height={px(21.)} text_color={cx.theme().muted_foreground}>
                        "We'll never share your email with anyone."
                    </div>
                </div>
                <div flex flex_row gap_4 w_full>
                    <div flex flex_col gap_2 flex_1 min_w_0>
                        <Label>"Phone"</Label>
                        <Input placeholder="+1 (555) 123-4567" />
                    </div>
                    <div flex flex_col gap_2 flex_1 min_w_0>
                        <Label>"Country"</Label>
                        <Select
                            value={self.country.clone()}
                            on_change={move |country, _, cx| entity.update(cx, |this, cx| {
                                this.country = country;
                                cx.notify();
                            })}
                            trigger=<SelectTrigger w_full />
                        >
                            <SelectContent>
                                <SelectGroup>
                                    <SelectItem value="us">"United States"</SelectItem>
                                    <SelectItem value="uk">"United Kingdom"</SelectItem>
                                    <SelectItem value="ca">"Canada"</SelectItem>
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    </div>
                </div>
                <div flex flex_col gap_2 w_full>
                    <Label>"Address"</Label>
                    <Input placeholder="123 Main St" />
                </div>
                <div flex flex_row items_center gap_2 w_full>
                    <Button variant={ButtonVariant::Outline}>"Cancel"</Button>
                    <Button>"Submit"</Button>
                </div>
            </div>
        }
    }
}
