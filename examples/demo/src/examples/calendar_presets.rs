use chrono::{Datelike, Days, Local, NaiveDate};
use gpui::{Context, IntoElement, Render, Window, prelude::*, px, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const PRESETS: [(&str, u64); 5] = [
    ("Today", 0),
    ("Tomorrow", 1),
    ("In 3 days", 3),
    ("In a week", 7),
    ("In 2 weeks", 14),
];

pub struct CalendarPresets {
    date: Option<NaiveDate>,
    month: NaiveDate,
}

impl CalendarPresets {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        let today = Local::now().date_naive();
        Self {
            date: NaiveDate::from_ymd_opt(today.year(), 2, 12),
            month: first_of_month(today),
        }
    }

    fn select_in(&mut self, days: u64, cx: &mut Context<Self>) {
        let date = Local::now().date_naive() + Days::new(days);
        self.date = Some(date);
        self.month = first_of_month(date);
        cx.notify();
    }
}

fn first_of_month(date: NaiveDate) -> NaiveDate {
    date - Days::new(date.day0().into())
}

impl Render for CalendarPresets {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = cx.entity();
        let navigate = cx.entity();
        markup! {
            <Card size={CardSize::Small} w={px(300.)}>
                <CardContent>
                    <Calendar
                        selected={self.date}
                        on_select={move |date, _, cx| select.update(cx, |this, cx| {
                            this.date = date;
                            cx.notify();
                        })}
                        month={self.month}
                        on_month_change={move |month, _, cx| navigate.update(cx, |this, cx| {
                            this.month = month;
                            cx.notify();
                        })}
                        fixed_weeks=true
                        p_0
                        cell_size={px(38.)}
                        bg={transparent_black()}
                    />
                </CardContent>
                <CardFooter flex_wrap gap_2>
                    for (ix, (label, days)) in PRESETS.into_iter().enumerate() {
                        <Button
                            id={("preset", ix)}
                            variant={ButtonVariant::Outline}
                            size={ButtonSize::Small}
                            flex_1
                            on_click={cx.listener(move |this, _, _, cx| this.select_in(days, cx))}
                        >
                            {label}
                        </Button>
                    }
                </CardFooter>
            </Card>
        }
    }
}
