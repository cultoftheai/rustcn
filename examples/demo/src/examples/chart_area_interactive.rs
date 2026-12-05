use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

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

pub struct ChartAreaInteractive {
    time_range: SharedString,
}

impl ChartAreaInteractive {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            time_range: "90d".into(),
        }
    }
}

impl Render for ChartAreaInteractive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        let data = filtered_data(&self.time_range)
            .iter()
            .map(|(date, desktop, mobile)| {
                ChartRow::new(*date)
                    .value("desktop", *desktop)
                    .value("mobile", *mobile)
            });
        let config = ChartConfig::new()
            .item("visitors", ChartConfigItem::new().label("Visitors"))
            .item(
                "desktop",
                ChartConfigItem::new().label("Desktop").color(theme.chart_1),
            )
            .item(
                "mobile",
                ChartConfigItem::new().label("Mobile").color(theme.chart_2),
            );
        markup! {
            <Card w_full pt_0>
                <CardHeader items_center border_b_1 border_color={theme.border} py_5>
                    <CardTitle>"Area Chart - Interactive"</CardTitle>
                    <CardDescription>"Showing total visitors for the last 3 months"</CardDescription>
                    <CardAction>
                        <Select
                            value={Some(self.time_range.clone())}
                            on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                                if let Some(value) = value {
                                    this.time_range = value;
                                    cx.notify();
                                }
                            })}
                            trigger=<SelectTrigger w={px(160.)} placeholder="Last 3 months" />
                        >
                            <SelectContent>
                                <SelectItem value="90d">"Last 3 months"</SelectItem>
                                <SelectItem value="30d">"Last 30 days"</SelectItem>
                                <SelectItem value="7d">"Last 7 days"</SelectItem>
                            </SelectContent>
                        </Select>
                    </CardAction>
                </CardHeader>
                <CardContent px_6 pt_6>
                    <ChartContainer config={config} h={px(250.)} w_full>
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
                            <Area data_key="desktop" fill_gradient={0.8, 0.1} stack_id="a" />
                            <ChartLegend content=<ChartLegendContent /> />
                        </AreaChart>
                    </ChartContainer>
                </CardContent>
            </Card>
        }
    }
}

fn filtered_data(time_range: &str) -> &'static [(&'static str, f64, f64)] {
    let days = match time_range {
        "30d" => 30,
        "7d" => 7,
        _ => 90,
    };
    &DATA[DATA.len() - days - 1..]
}

fn short_date(date: &str) -> String {
    let month = date[5..7].parse::<usize>().unwrap_or(1);
    let day = date[8..10].parse::<u32>().unwrap_or(1);
    format!("{} {day}", MONTHS[month - 1])
}
