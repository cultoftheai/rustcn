use chrono::NaiveDate;
use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CalendarCaption {
    date: Option<NaiveDate>,
}

impl CalendarCaption {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { date: None }
    }
}

impl Render for CalendarCaption {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Calendar
                selected={self.date}
                on_select={move |date, _, cx| entity.update(cx, |this, cx| {
                    this.date = date;
                    cx.notify();
                })}
                caption_layout={CalendarCaptionLayout::Dropdown}
                rounded={cx.theme().radius_lg}
                border_1
                border_color={cx.theme().border}
            />
        }
    }
}
