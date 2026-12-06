//! The "Total Visitors" card with its stacked area chart and time range picker
//! (`chart-area-interactive.tsx`).

use gpui::{AnyElement, Context, IntoElement, Pixels, SharedString, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::{Dashboard01, layout::Layout};

/// The card width from which the description is the long one (`@[540px]/card`).
const LONG_DESCRIPTION_WIDTH: f32 = 540.;

/// The card width from which the time range is a toggle group instead of a select
/// (`@[767px]/card`).
const TOGGLE_GROUP_WIDTH: f32 = 767.;

/// The time ranges: their value and their label.
const TIME_RANGES: [(&str, &str); 3] = [
    ("90d", "Last 3 months"),
    ("30d", "Last 30 days"),
    ("7d", "Last 7 days"),
];

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const DATA: [(&str, f64, f64); 91] = [
    ("2024-04-01", 222., 150.),
    ("2024-04-02", 97., 180.),
    ("2024-04-03", 167., 120.),
    ("2024-04-04", 242., 260.),
    ("2024-04-05", 373., 290.),
    ("2024-04-06", 301., 340.),
    ("2024-04-07", 245., 180.),
    ("2024-04-08", 409., 320.),
    ("2024-04-09", 59., 110.),
    ("2024-04-10", 261., 190.),
    ("2024-04-11", 327., 350.),
    ("2024-04-12", 292., 210.),
    ("2024-04-13", 342., 380.),
    ("2024-04-14", 137., 220.),
    ("2024-04-15", 120., 170.),
    ("2024-04-16", 138., 190.),
    ("2024-04-17", 446., 360.),
    ("2024-04-18", 364., 410.),
    ("2024-04-19", 243., 180.),
    ("2024-04-20", 89., 150.),
    ("2024-04-21", 137., 200.),
    ("2024-04-22", 224., 170.),
    ("2024-04-23", 138., 230.),
    ("2024-04-24", 387., 290.),
    ("2024-04-25", 215., 250.),
    ("2024-04-26", 75., 130.),
    ("2024-04-27", 383., 420.),
    ("2024-04-28", 122., 180.),
    ("2024-04-29", 315., 240.),
    ("2024-04-30", 454., 380.),
    ("2024-05-01", 165., 220.),
    ("2024-05-02", 293., 310.),
    ("2024-05-03", 247., 190.),
    ("2024-05-04", 385., 420.),
    ("2024-05-05", 481., 390.),
    ("2024-05-06", 498., 520.),
    ("2024-05-07", 388., 300.),
    ("2024-05-08", 149., 210.),
    ("2024-05-09", 227., 180.),
    ("2024-05-10", 293., 330.),
    ("2024-05-11", 335., 270.),
    ("2024-05-12", 197., 240.),
    ("2024-05-13", 197., 160.),
    ("2024-05-14", 448., 490.),
    ("2024-05-15", 473., 380.),
    ("2024-05-16", 338., 400.),
    ("2024-05-17", 499., 420.),
    ("2024-05-18", 315., 350.),
    ("2024-05-19", 235., 180.),
    ("2024-05-20", 177., 230.),
    ("2024-05-21", 82., 140.),
    ("2024-05-22", 81., 120.),
    ("2024-05-23", 252., 290.),
    ("2024-05-24", 294., 220.),
    ("2024-05-25", 201., 250.),
    ("2024-05-26", 213., 170.),
    ("2024-05-27", 420., 460.),
    ("2024-05-28", 233., 190.),
    ("2024-05-29", 78., 130.),
    ("2024-05-30", 340., 280.),
    ("2024-05-31", 178., 230.),
    ("2024-06-01", 178., 200.),
    ("2024-06-02", 470., 410.),
    ("2024-06-03", 103., 160.),
    ("2024-06-04", 439., 380.),
    ("2024-06-05", 88., 140.),
    ("2024-06-06", 294., 250.),
    ("2024-06-07", 323., 370.),
    ("2024-06-08", 385., 320.),
    ("2024-06-09", 438., 480.),
    ("2024-06-10", 155., 200.),
    ("2024-06-11", 92., 150.),
    ("2024-06-12", 492., 420.),
    ("2024-06-13", 81., 130.),
    ("2024-06-14", 426., 380.),
    ("2024-06-15", 307., 350.),
    ("2024-06-16", 371., 310.),
    ("2024-06-17", 475., 520.),
    ("2024-06-18", 107., 170.),
    ("2024-06-19", 341., 290.),
    ("2024-06-20", 408., 450.),
    ("2024-06-21", 169., 210.),
    ("2024-06-22", 317., 270.),
    ("2024-06-23", 480., 530.),
    ("2024-06-24", 132., 180.),
    ("2024-06-25", 141., 190.),
    ("2024-06-26", 434., 380.),
    ("2024-06-27", 448., 490.),
    ("2024-06-28", 149., 200.),
    ("2024-06-29", 103., 160.),
    ("2024-06-30", 446., 400.),
];

/// The card of the chart, as wide as the sections of the page.
pub(super) fn chart_area_interactive(
    dashboard: &Dashboard01,
    layout: Layout,
    cx: &Context<Dashboard01>,
) -> impl IntoElement {
    let card_width = layout.section_width();
    let (padding_x, padding_top) = if layout.small() {
        (px(24.), px(24.))
    } else {
        (px(8.), px(16.))
    };
    markup! {
        <Card>
            <CardHeader>
                <CardTitle>"Total Visitors"</CardTitle>
                <CardDescription>{description(card_width)}</CardDescription>
                <CardAction>{time_range_picker(dashboard, card_width, cx)}</CardAction>
            </CardHeader>
            <CardContent px={padding_x} pt={padding_top}>
                {chart(&dashboard.time_range, cx)}
            </CardContent>
        </Card>
    }
}

fn description(card_width: Pixels) -> &'static str {
    if card_width >= px(LONG_DESCRIPTION_WIDTH) {
        "Total for the last 3 months"
    } else {
        "Last 3 months"
    }
}

/// An outline toggle group in a wide card, a small select in a narrow one.
fn time_range_picker(
    dashboard: &Dashboard01,
    card_width: Pixels,
    cx: &Context<Dashboard01>,
) -> AnyElement {
    if card_width >= px(TOGGLE_GROUP_WIDTH) {
        time_range_toggle_group(dashboard, cx).into_any_element()
    } else {
        time_range_select(dashboard, cx).into_any_element()
    }
}

fn time_range_toggle_group(dashboard: &Dashboard01, cx: &Context<Dashboard01>) -> impl IntoElement {
    let view = cx.entity();
    markup! {
        <ToggleGroup
            variant={ToggleVariant::Outline}
            value={[dashboard.time_range.clone()]}
            on_change={move |value: Vec<SharedString>, _, cx| view.update(cx, |this, cx| {
                this.time_range = value.into_iter().next().unwrap_or_else(|| "90d".into());
                cx.notify();
            })}
        >
            for (value, label) in TIME_RANGES {
                <ToggleGroupItem value={value} px_4>{label}</ToggleGroupItem>
            }
        </ToggleGroup>
    }
}

fn time_range_select(dashboard: &Dashboard01, cx: &Context<Dashboard01>) -> impl IntoElement {
    let view = cx.entity();
    markup! {
        <Select
            value={Some(dashboard.time_range.clone())}
            on_change={move |value, _, cx| view.update(cx, |this, cx| {
                if let Some(value) = value {
                    this.time_range = value;
                    cx.notify();
                }
            })}
            trigger=<SelectTrigger size={SelectSize::Small} w={px(160.)} placeholder="Last 3 months" />
        >
            <SelectContent>
                <SelectGroup>
                    for (value, label) in TIME_RANGES {
                        <SelectItem value={value}>{label}</SelectItem>
                    }
                </SelectGroup>
            </SelectContent>
        </Select>
    }
}

/// The 250px stacked area chart of the desktop and mobile visitors in the time range.
fn chart(time_range: &str, cx: &Context<Dashboard01>) -> impl IntoElement {
    let data = filtered_data(time_range).iter().map(|(date, desktop, mobile)| {
        ChartRow::new(*date)
            .value("desktop", *desktop)
            .value("mobile", *mobile)
    });
    markup! {
        <ChartContainer config={config(cx.theme())} h={px(250.)} w_full>
            <AreaChart data={data}>
                <CartesianGrid />
                <XAxis tick_margin={px(8.)} min_tick_gap={px(32.)} tick_formatter={short_date} />
                <ChartTooltip
                    cursor=false
                    content=<ChartTooltipContent
                        label_formatter={short_date}
                        indicator={ChartTooltipIndicator::Dot}
                    />
                />
                <Area data_key="mobile" fill_gradient={0.8, 0.1} stack_id="a" />
                <Area data_key="desktop" fill_gradient={1.0, 0.1} stack_id="a" />
            </AreaChart>
        </ChartContainer>
    }
}

/// The labels of the data keys, both drawn in the primary color.
fn config(theme: &Theme) -> ChartConfig {
    ChartConfig::new()
        .item("visitors", ChartConfigItem::new().label("Visitors"))
        .item(
            "desktop",
            ChartConfigItem::new().label("Desktop").color(theme.primary),
        )
        .item(
            "mobile",
            ChartConfigItem::new().label("Mobile").color(theme.primary),
        )
}

/// The rows from the start of the time range to 2024-06-30, the last day of the data.
fn filtered_data(time_range: &str) -> &'static [(&'static str, f64, f64)] {
    let days = match time_range {
        "30d" => 30,
        "7d" => 7,
        _ => 90,
    };
    &DATA[DATA.len() - days - 1..]
}

/// `2024-04-07` as `Apr 7`.
fn short_date(date: &str) -> String {
    let month = date[5..7].parse::<usize>().unwrap_or(1);
    let day = date[8..10].parse::<u32>().unwrap_or(1);
    format!("{} {day}", MONTHS[month - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_range_keeps_the_days_since_its_start() {
        assert_eq!(filtered_data("90d").len(), 91);
        assert_eq!(filtered_data("30d")[0].0, "2024-05-31");
        assert_eq!(filtered_data("7d")[0].0, "2024-06-23");
    }

    #[test]
    fn dates_are_short_month_and_day() {
        assert_eq!(short_date("2024-04-07"), "Apr 7");
    }

    #[test]
    fn narrow_card_shows_the_short_description() {
        assert_eq!(description(px(440.)), "Last 3 months");
        assert_eq!(description(px(1096.)), "Total for the last 3 months");
    }
}
