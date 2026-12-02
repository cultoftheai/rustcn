use chrono::{Datelike, Local, NaiveDate};
use gpui::{Context, IntoElement, Render, Window, prelude::*, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CalendarWeekNumbers {
    first: NaiveDate,
    date: Option<NaiveDate>,
}

impl CalendarWeekNumbers {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        let first = NaiveDate::from_ymd_opt(Local::now().year(), 1, 12).unwrap_or_default();
        Self {
            first,
            date: Some(first),
        }
    }
}

impl Render for CalendarWeekNumbers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Card p_0>
                <CardContent p_0>
                    <Calendar
                        default_month={self.first}
                        selected={self.date}
                        on_select={move |date, _, cx| entity.update(cx, |this, cx| {
                            this.date = date;
                            cx.notify();
                        })}
                        show_week_number=true
                        bg={transparent_black()}
                    />
                </CardContent>
            </Card>
        }
    }
}
