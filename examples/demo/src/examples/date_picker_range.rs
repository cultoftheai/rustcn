use chrono::{Datelike, Days, Local, NaiveDate};
use gpui::{
    Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px, relative,
    transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DatePickerRange {
    open: bool,
    range: Option<DateRange>,
}

impl DatePickerRange {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        let from = NaiveDate::from_ymd_opt(Local::now().year(), 1, 20).unwrap_or_default();
        Self {
            open: false,
            range: Some(DateRange {
                from,
                to: from + Days::new(20),
            }),
        }
    }
}

impl Render for DatePickerRange {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open_view, select_view) = (cx.entity(), cx.entity());
        let label = self.range.map_or_else(
            || "Pick a date".to_string(),
            |range| {
                format!(
                    "{} - {}",
                    range.from.format("%b %d, %Y"),
                    range.to.format("%b %d, %Y")
                )
            },
        );
        markup! {
            <div flex flex_col gap_2 w={px(240.)}>
                <Label line_height={relative(1.375)}>"Date Picker Range"</Label>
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
                        icon_start={IconName::Calendar}
                    >{label}</Button>
                >
                    <PopoverContent w_auto p_0 align={PopoverAlign::Start}>
                        <Calendar
                            mode={CalendarMode::Range}
                            default_month={self.range.map_or_else(|| Local::now().date_naive(), |range| range.from)}
                            selected_range={self.range}
                            on_select_range={move |range, _, cx| select_view.update(cx, |this, cx| {
                                this.range = range;
                                cx.notify();
                            })}
                            number_of_months={2}
                            bg={transparent_black()}
                        />
                    </PopoverContent>
                </Popover>
            </div>
        }
    }
}
