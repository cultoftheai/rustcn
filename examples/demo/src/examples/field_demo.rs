use gpui::{
    Context, Entity, Focusable, FontWeight, IntoElement, Render, SharedString, Window, div,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const MONTHS: [&str; 12] = [
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
];
const YEARS: [&str; 6] = ["2024", "2025", "2026", "2027", "2028", "2029"];

pub struct FieldDemo {
    name: Entity<InputState>,
    number: Entity<InputState>,
    cvv: Entity<InputState>,
    comments: Entity<TextareaState>,
    month: Option<SharedString>,
    year: Option<SharedString>,
    same_as_shipping: bool,
}

impl FieldDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(InputState::new),
            number: cx.new(InputState::new),
            cvv: cx.new(InputState::new),
            comments: cx.new(TextareaState::new),
            month: None,
            year: None,
            same_as_shipping: true,
        }
    }

    fn payment_method(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.name.clone();
        let number = self.number.clone();
        let cvv = self.cvv.clone();
        let month = cx.entity();
        let year = cx.entity();
        markup! {
            <FieldSet>
                <FieldLegend>"Payment Method"</FieldLegend>
                <FieldDescription>"All transactions are secure and encrypted"</FieldDescription>
                <FieldGroup>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&name.focus_handle(cx))}>
                            "Name on Card"
                        </FieldLabel>
                        <Input state={&self.name} placeholder="Evil Rabbit" />
                    </Field>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&number.focus_handle(cx))}>
                            "Card Number"
                        </FieldLabel>
                        <Input state={&self.number} placeholder="1234 5678 9012 3456" />
                        <FieldDescription>"Enter your 16-digit card number"</FieldDescription>
                    </Field>
                    <div flex gap_4 w_full>
                        <Field flex_1 min_w_0>
                            <FieldLabel>"Month"</FieldLabel>
                            <Select
                                value={self.month.clone()}
                                on_change={move |value, _, cx| month.update(cx, |this, cx| {
                                    this.month = value;
                                    cx.notify();
                                })}
                                trigger=<SelectTrigger w_full />
                            >
                                <SelectContent>
                                    <SelectGroup>
                                        <SelectItem>"MM"</SelectItem>
                                        for month in MONTHS {
                                            <SelectItem value={month}>{month}</SelectItem>
                                        }
                                    </SelectGroup>
                                </SelectContent>
                            </Select>
                        </Field>
                        <Field flex_1 min_w_0>
                            <FieldLabel>"Year"</FieldLabel>
                            <Select
                                value={self.year.clone()}
                                on_change={move |value, _, cx| year.update(cx, |this, cx| {
                                    this.year = value;
                                    cx.notify();
                                })}
                                trigger=<SelectTrigger w_full />
                            >
                                <SelectContent>
                                    <SelectGroup>
                                        <SelectItem>"YYYY"</SelectItem>
                                        for year in YEARS {
                                            <SelectItem value={year}>{year}</SelectItem>
                                        }
                                    </SelectGroup>
                                </SelectContent>
                            </Select>
                        </Field>
                        <Field flex_1 min_w_0>
                            <FieldLabel on_click={move |_, window, cx| window.focus(&cvv.focus_handle(cx))}>
                                "CVV"
                            </FieldLabel>
                            <Input state={&self.cvv} placeholder="123" />
                        </Field>
                    </div>
                </FieldGroup>
            </FieldSet>
        }
    }

    fn billing_address(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let label = cx.entity();
        markup! {
            <FieldSet>
                <FieldLegend>"Billing Address"</FieldLegend>
                <FieldDescription>"The billing address associated with your payment method"</FieldDescription>
                <FieldGroup>
                    <Field orientation={FieldOrientation::Horizontal}>
                        <Checkbox
                            checked={self.same_as_shipping}
                            on_change={move |checked, _, cx| entity.update(cx, |this, cx| {
                                this.same_as_shipping = checked;
                                cx.notify();
                            })}
                        />
                        <FieldLabel
                            font_weight={FontWeight::NORMAL}
                            on_click={move |_, _, cx| label.update(cx, |this, cx| {
                                this.same_as_shipping = !this.same_as_shipping;
                                cx.notify();
                            })}
                        >
                            "Same as shipping address"
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </FieldSet>
        }
    }

    fn comments(&self) -> impl IntoElement {
        let comments = self.comments.clone();
        markup! {
            <FieldSet>
                <FieldGroup>
                    <Field>
                        <FieldLabel on_click={move |_, window, cx| window.focus(&comments.focus_handle(cx))}>
                            "Comments"
                        </FieldLabel>
                        <Textarea state={&self.comments} placeholder="Add any additional comments" />
                    </Field>
                </FieldGroup>
            </FieldSet>
        }
    }
}

impl Render for FieldDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div w_full max_w={px(448.)}>
                <FieldGroup>
                    {self.payment_method(cx)}
                    <FieldSeparator />
                    {self.billing_address(cx)}
                    {self.comments()}
                    <Field orientation={FieldOrientation::Horizontal}>
                        <Button>"Submit"</Button>
                        <Button variant={ButtonVariant::Outline}>"Cancel"</Button>
                    </Field>
                </FieldGroup>
            </div>
        }
    }
}
