use gpui::{
    Context, Edges, FontWeight, IntoElement, Render, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const DATA: [(&str, u32, u32); 91] = [
    ("2024-04-01", 222, 150),
    ("2024-04-02", 97, 180),
    ("2024-04-03", 167, 120),
    ("2024-04-04", 242, 260),
    ("2024-04-05", 373, 290),
    ("2024-04-06", 301, 340),
    ("2024-04-07", 245, 180),
    ("2024-04-08", 409, 320),
    ("2024-04-09", 59, 110),
    ("2024-04-10", 261, 190),
    ("2024-04-11", 327, 350),
    ("2024-04-12", 292, 210),
    ("2024-04-13", 342, 380),
    ("2024-04-14", 137, 220),
    ("2024-04-15", 120, 170),
    ("2024-04-16", 138, 190),
    ("2024-04-17", 446, 360),
    ("2024-04-18", 364, 410),
    ("2024-04-19", 243, 180),
    ("2024-04-20", 89, 150),
    ("2024-04-21", 137, 200),
    ("2024-04-22", 224, 170),
    ("2024-04-23", 138, 230),
    ("2024-04-24", 387, 290),
    ("2024-04-25", 215, 250),
    ("2024-04-26", 75, 130),
    ("2024-04-27", 383, 420),
    ("2024-04-28", 122, 180),
    ("2024-04-29", 315, 240),
    ("2024-04-30", 454, 380),
    ("2024-05-01", 165, 220),
    ("2024-05-02", 293, 310),
    ("2024-05-03", 247, 190),
    ("2024-05-04", 385, 420),
    ("2024-05-05", 481, 390),
    ("2024-05-06", 498, 520),
    ("2024-05-07", 388, 300),
    ("2024-05-08", 149, 210),
    ("2024-05-09", 227, 180),
    ("2024-05-10", 293, 330),
    ("2024-05-11", 335, 270),
    ("2024-05-12", 197, 240),
    ("2024-05-13", 197, 160),
    ("2024-05-14", 448, 490),
    ("2024-05-15", 473, 380),
    ("2024-05-16", 338, 400),
    ("2024-05-17", 499, 420),
    ("2024-05-18", 315, 350),
    ("2024-05-19", 235, 180),
    ("2024-05-20", 177, 230),
    ("2024-05-21", 82, 140),
    ("2024-05-22", 81, 120),
    ("2024-05-23", 252, 290),
    ("2024-05-24", 294, 220),
    ("2024-05-25", 201, 250),
    ("2024-05-26", 213, 170),
    ("2024-05-27", 420, 460),
    ("2024-05-28", 233, 190),
    ("2024-05-29", 78, 130),
    ("2024-05-30", 340, 280),
    ("2024-05-31", 178, 230),
    ("2024-06-01", 178, 200),
    ("2024-06-02", 470, 410),
    ("2024-06-03", 103, 160),
    ("2024-06-04", 439, 380),
    ("2024-06-05", 88, 140),
    ("2024-06-06", 294, 250),
    ("2024-06-07", 323, 370),
    ("2024-06-08", 385, 320),
    ("2024-06-09", 438, 480),
    ("2024-06-10", 155, 200),
    ("2024-06-11", 92, 150),
    ("2024-06-12", 492, 420),
    ("2024-06-13", 81, 130),
    ("2024-06-14", 426, 380),
    ("2024-06-15", 307, 350),
    ("2024-06-16", 371, 310),
    ("2024-06-17", 475, 520),
    ("2024-06-18", 107, 170),
    ("2024-06-19", 341, 290),
    ("2024-06-20", 408, 450),
    ("2024-06-21", 169, 210),
    ("2024-06-22", 317, 270),
    ("2024-06-23", 480, 530),
    ("2024-06-24", 132, 180),
    ("2024-06-25", 141, 190),
    ("2024-06-26", 434, 380),
    ("2024-06-27", 448, 490),
    ("2024-06-28", 149, 200),
    ("2024-06-29", 103, 160),
    ("2024-06-30", 446, 400),
];

pub struct ChartDemo {
    active: &'static str,
}

impl ChartDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { active: "desktop" }
    }
}

impl Render for ChartDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        let data = DATA.map(|(date, desktop, mobile)| {
            ChartRow::new(date)
                .value("desktop", desktop as f64)
                .value("mobile", mobile as f64)
        });
        let config = ChartConfig::new()
            .item("views", ChartConfigItem::new().label("Page Views"))
            .item(
                "desktop",
                ChartConfigItem::new().label("Desktop").color(theme.chart_2),
            )
            .item(
                "mobile",
                ChartConfigItem::new().label("Mobile").color(theme.chart_1),
            );
        let totals = [
            (
                "desktop",
                "Desktop",
                DATA.iter().map(|row| row.1).sum::<u32>(),
            ),
            (
                "mobile",
                "Mobile",
                DATA.iter().map(|row| row.2).sum::<u32>(),
            ),
        ];
        markup! {
            <Card w_full py_0 pb_4>
                <CardHeader p_0 items_center border_b_1 border_color={theme.border}>
                    <CardTitle px_6>"Bar Chart - Interactive"</CardTitle>
                    <CardDescription px_6>"Showing total visitors for the last 3 months"</CardDescription>
                    <CardAction>
                        <div flex>
                            for (ix, (key, label, total)) in totals.into_iter().enumerate() {
                                <div
                                    id={("chart", ix)}
                                    flex
                                    flex_1
                                    flex_col
                                    justify_center
                                    gap_1
                                    border_l_1
                                    border_color={theme.border}
                                    px_8
                                    py_6
                                    when={self.active == key, |button| button.bg(theme.muted.opacity(0.5))}
                                    on_click={{
                                        let entity = entity.clone();
                                        move |_, _, cx| entity.update(cx, |this, cx| {
                                            this.active = key;
                                            cx.notify();
                                        })
                                    }}
                                >
                                    <div text_xs text_color={theme.muted_foreground}>{label}</div>
                                    <div text_3xl line_height={relative(1.)} font_weight={FontWeight::BOLD}>
                                        {grouped(total)}
                                    </div>
                                </div>
                            }
                        </div>
                    </CardAction>
                </CardHeader>
                <CardContent p_6>
                    <ChartContainer config={config} h={px(250.)} w_full>
                        <BarChart
                            data={data}
                            margin={Edges { top: px(0.), right: px(12.), bottom: px(0.), left: px(12.) }}
                        >
                            <CartesianGrid />
                            <XAxis tick_margin={px(8.)} min_tick_gap={px(32.)} tick_formatter={short_date} />
                            <ChartTooltip
                                content=<ChartTooltipContent w={px(150.)} name_key="views" label_formatter={long_date} />
                            />
                            <Bar data_key={self.active} />
                        </BarChart>
                    </ChartContainer>
                </CardContent>
            </Card>
        }
    }
}

fn short_date(date: &str) -> String {
    let month = date[5..7].parse::<usize>().unwrap_or(1);
    let day = date[8..10].parse::<u32>().unwrap_or(1);
    format!("{} {day}", MONTHS[month - 1])
}

fn long_date(date: &str) -> String {
    format!("{}, {}", short_date(date), &date[..4])
}

fn grouped(value: u32) -> String {
    let digits = value.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}
