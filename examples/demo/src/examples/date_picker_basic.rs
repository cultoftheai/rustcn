use chrono::{Datelike, Local, NaiveDate};
use gpui::{
    Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px, relative,
    transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DatePickerBasic {
    open: bool,
    date: Option<NaiveDate>,
}

impl DatePickerBasic {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            date: None,
        }
    }
}

fn format_date(date: NaiveDate) -> String {
    let suffix = match date.day() {
        1 | 21 | 31 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => "th",
    };
    format!(
        "{} {}{suffix}, {}",
        date.format("%B"),
        date.day(),
        date.year()
    )
}

impl Render for DatePickerBasic {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open_view, select_view) = (cx.entity(), cx.entity());
        let label = self
            .date
            .map_or_else(|| "Pick a date".to_string(), format_date);
        markup! {
            <div flex flex_col gap_2 w={px(176.)}>
                <Label line_height={relative(1.375)}>"Date"</Label>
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
                            on_select={move |date, _, cx| select_view.update(cx, |this, cx| {
                                this.date = date;
                                cx.notify();
                            })}
                            default_month={self.date.unwrap_or_else(|| Local::now().date_naive())}
                            bg={transparent_black()}
                        />
                    </PopoverContent>
                </Popover>
            </div>
        }
    }
}
