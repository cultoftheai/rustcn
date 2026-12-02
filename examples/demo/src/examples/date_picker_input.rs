use chrono::NaiveDate;
use gpui::{
    Context, Entity, IntoElement, KeyDownEvent, Render, Window, div, prelude::*, px,
    transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FORMAT: &str = "%B %d, %Y";

pub struct DatePickerInput {
    open: bool,
    date: Option<NaiveDate>,
    month: NaiveDate,
    input: Entity<InputState>,
}

impl DatePickerInput {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap_or_default();
        let input = cx.new(|cx| {
            let mut input = InputState::new(cx);
            input.set_text(date.format(FORMAT).to_string(), cx);
            input
        });
        cx.subscribe(&input, |this, input, _: &InputEvent, cx| {
            let text = input.read(cx).text();
            if let Ok(date) = NaiveDate::parse_from_str(&text, FORMAT) {
                this.date = Some(date);
                this.month = date;
                cx.notify();
            }
        })
        .detach();
        Self {
            open: false,
            date: Some(date),
            month: date,
            input,
        }
    }

    fn select(&mut self, date: Option<NaiveDate>, cx: &mut Context<Self>) {
        self.date = date;
        let text = date.map(|date| date.format(FORMAT).to_string());
        self.input
            .update(cx, |input, cx| input.set_text(text.unwrap_or_default(), cx));
        self.open = false;
        cx.notify();
    }
}

impl Render for DatePickerInput {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open_view, month_view, select_view) = (cx.entity(), cx.entity(), cx.entity());
        markup! {
            <Field w={px(192.)}>
                <FieldLabel>"Subscription Date"</FieldLabel>
                <div
                    on_key_down={cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        if event.keystroke.key == "down" {
                            this.open = true;
                            cx.notify();
                        }
                    })}
                >
                    <InputGroup>
                        <InputGroupInput state={&self.input} placeholder="June 01, 2025" />
                        <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                            <Popover
                                open={self.open}
                                on_open_change={move |open, _, cx| open_view.update(cx, |this, cx| {
                                    this.open = open;
                                    cx.notify();
                                })}
                                trigger=<InputGroupButton
                                    size={InputGroupButtonSize::IconExtraSmall}
                                    expanded={self.open}
                                >
                                    {Icon::new(IconName::Calendar)}
                                </InputGroupButton>
                            >
                                <PopoverContent
                                    w_auto
                                    p_0
                                    overflow_hidden
                                    align={PopoverAlign::End}
                                    align_offset={px(-8.)}
                                    side_offset={px(10.)}
                                >
                                    <Calendar
                                        selected={self.date}
                                        month={self.month}
                                        on_month_change={move |month, _, cx| month_view.update(cx, |this, cx| {
                                            this.month = month;
                                            cx.notify();
                                        })}
                                        on_select={move |date, _, cx| select_view.update(cx, |this, cx| this.select(date, cx))}
                                        bg={transparent_black()}
                                    />
                                </PopoverContent>
                            </Popover>
                        </InputGroupAddon>
                    </InputGroup>
                </div>
            </Field>
        }
    }
}
