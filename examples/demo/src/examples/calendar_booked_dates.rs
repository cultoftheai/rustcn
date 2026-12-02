use chrono::{Datelike, Days, Local, NaiveDate};
use gpui::{Context, IntoElement, Render, Window, prelude::*, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CalendarBookedDates {
    date: Option<NaiveDate>,
}

impl CalendarBookedDates {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            date: NaiveDate::from_ymd_opt(Local::now().year(), 1, 6),
        }
    }
}

impl Render for CalendarBookedDates {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let first = NaiveDate::from_ymd_opt(Local::now().year(), 1, 12).unwrap_or_default();
        let booked: Vec<NaiveDate> = (0..15).map(|day| first + Days::new(day)).collect();
        markup! {
            <Card p_0>
                <CardContent p_0>
                    <Calendar
                        default_month={self.date.unwrap_or(first)}
                        selected={self.date}
                        on_select={move |date, _, cx| entity.update(cx, |this, cx| {
                            this.date = date;
                            cx.notify();
                        })}
                        disabled_dates={booked.clone()}
                        line_through_dates={booked}
                        bg={transparent_black()}
                    />
                </CardContent>
            </Card>
        }
    }
}
