use chrono::{Datelike, Days, Local, NaiveDate, Weekday};
use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CalendarCustomDays {
    from: NaiveDate,
    range: Option<DateRange>,
}

impl CalendarCustomDays {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        let from = NaiveDate::from_ymd_opt(Local::now().year(), 12, 8).unwrap_or_default();
        Self {
            from,
            range: Some(DateRange {
                from,
                to: from + Days::new(10),
            }),
        }
    }
}

fn price(date: NaiveDate) -> SharedString {
    match date.weekday() {
        Weekday::Sat | Weekday::Sun => "$120".into(),
        _ => "$100".into(),
    }
}

impl Render for CalendarCustomDays {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Card p_0>
                <CardContent p_0>
                    <Calendar
                        mode={CalendarMode::Range}
                        default_month={self.from}
                        selected_range={self.range}
                        on_select_range={move |range, _, cx| entity.update(cx, |this, cx| {
                            this.range = range;
                            cx.notify();
                        })}
                        caption_layout={CalendarCaptionLayout::Dropdown}
                        cell_size={px(48.)}
                        format_month_dropdown={|month: NaiveDate| month.format("%B").to_string().into()}
                        day_text={|day: CalendarDay| (!day.outside).then(|| price(day.date))}
                        bg={transparent_black()}
                    />
                </CardContent>
            </Card>
        }
    }
}
