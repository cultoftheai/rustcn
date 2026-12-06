use chrono::{Local, NaiveDate};
use gpui::{Context, FontWeight, IntoElement, Render, Window, prelude::*, px, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DatePickerDob {
    open: bool,
    date: Option<NaiveDate>,
}

impl DatePickerDob {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            date: None,
        }
    }
}

impl Render for DatePickerDob {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open_view, select_view) = (cx.entity(), cx.entity());
        let label = self.date.map_or_else(
            || "Select date".to_string(),
            |date| date.format("%-m/%-d/%Y").to_string(),
        );
        markup! {
            <Field w={px(176.)}>
                <FieldLabel>"Date of birth"</FieldLabel>
                <Popover
                    open={self.open}
                    on_open_change={move |open, _, cx| open_view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                    trigger=<Button
                        variant={ButtonVariant::Outline}
                        expanded={self.open}
                        w_full
                        justify_start
                        font_weight={FontWeight::NORMAL}
                    >{label}</Button>
                >
                    <PopoverContent w_auto p_0 align={PopoverAlign::Start}>
                        <Calendar
                            selected={self.date}
                            default_month={self.date.unwrap_or_else(|| Local::now().date_naive())}
                            caption_layout={CalendarCaptionLayout::Dropdown}
                            on_select={move |date, _, cx| select_view.update(cx, |this, cx| {
                                this.date = date;
                                this.open = false;
                                cx.notify();
                            })}
                            bg={transparent_black()}
                        />
                    </PopoverContent>
                </Popover>
            </Field>
        }
    }
}
