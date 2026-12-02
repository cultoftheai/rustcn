use chrono::{Datelike, Days, Local, NaiveDate};
use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CalendarRange {
    from: NaiveDate,
    range: Option<DateRange>,
}

impl CalendarRange {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        let from = NaiveDate::from_ymd_opt(Local::now().year(), 1, 12).unwrap_or_default();
        Self {
            from,
            range: Some(DateRange {
                from,
                to: from + Days::new(30),
            }),
        }
    }
}

impl Render for CalendarRange {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Calendar
                mode={CalendarMode::Range}
                default_month={self.from}
                selected_range={self.range}
                on_select_range={move |range, _, cx| entity.update(cx, |this, cx| {
                    this.range = range;
                    cx.notify();
                })}
                number_of_months={2}
                rounded={cx.theme().radius_lg}
                border_1
                border_color={cx.theme().border}
            />
        }
    }
}
