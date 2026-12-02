use gpui::{IntoElement, prelude::*, px, rgb};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn chart_example_legend() -> impl IntoElement {
    let data = [
        ("January", 186., 80.),
        ("February", 305., 200.),
        ("March", 237., 120.),
        ("April", 73., 190.),
        ("May", 209., 130.),
        ("June", 214., 140.),
    ]
    .map(|(month, desktop, mobile)| {
        ChartRow::new(month)
            .value("desktop", desktop)
            .value("mobile", mobile)
    });
    let config = ChartConfig::new()
        .item(
            "desktop",
            ChartConfigItem::new().label("Desktop").color(rgb(0x2563eb)),
        )
        .item(
            "mobile",
            ChartConfigItem::new().label("Mobile").color(rgb(0x60a5fa)),
        );
    markup! {
        <ChartContainer config={config} w_full min_h={px(200.)}>
            <BarChart data={data}>
                <CartesianGrid />
                <XAxis tick_margin={px(10.)} tick_formatter={|month: &str| month[..3].to_string()} />
                <ChartTooltip content=<ChartTooltipContent /> />
                <ChartLegend content=<ChartLegendContent /> />
                <Bar data_key="desktop" radius={px(4.)} />
                <Bar data_key="mobile" radius={px(4.)} />
            </BarChart>
        </ChartContainer>
    }
}
