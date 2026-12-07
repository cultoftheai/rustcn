use gpui::{App, FontWeight, IntoElement, Transformation, div, prelude::*, px, radians, svg};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn chart_tooltip(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <div flex flex_wrap w_full max_w={px(448.)} justify_center text_color={theme.foreground}>
            <div relative flex w={px(224.)} h={px(137.)} items_center justify_center p_4>
                <ChartTooltipContent
                    label="Page Views"
                    payload={vec![
                        ChartTooltipItem::new("Desktop", 186., theme.chart_1),
                        ChartTooltipItem::new("Mobile", 80., theme.chart_2),
                    ]}
                    w={px(128.)}
                />
                <div absolute top={px(45.)} left={px(-35.)} text_sm font_weight={FontWeight::MEDIUM}>
                    "Label"
                </div>
                <svg
                    path="images/chart-tooltip-label-arrow.svg"
                    absolute
                    top={px(50.)}
                    left={px(5.)}
                    w={px(50.)}
                    h={px(12.)}
                    text_color={theme.foreground}
                />
            </div>
            <div relative flex w={px(224.)} h={px(137.)} items_center justify_center p_4>
                <ChartTooltipContent
                    label="Browser"
                    hide_label=true
                    payload={vec![
                        ChartTooltipItem::new("Chrome", 1286., theme.chart_3),
                        ChartTooltipItem::new("Firefox", 1000., theme.chart_4),
                    ]}
                    indicator={ChartTooltipIndicator::Dashed}
                    w={px(128.)}
                />
                <div absolute top={px(0.)} left={px(122.)} text_sm font_weight={FontWeight::MEDIUM}>
                    "Name"
                </div>
                <svg
                    path="images/chart-tooltip-name-arrow.svg"
                    absolute
                    top={px(10.)}
                    left={px(85.)}
                    w={px(35.)}
                    h={px(42.)}
                    text_color={theme.foreground}
                />
            </div>
            <div relative flex w={px(224.)} h={px(137.)} items_center justify_center p_4>
                <ChartTooltipContent
                    label="Page Views"
                    payload={vec![ChartTooltipItem::new("Desktop", 12486., theme.chart_3)]}
                    indicator={ChartTooltipIndicator::Line}
                    w={px(144.)}
                />
            </div>
            <div relative flex w={px(224.)} h={px(137.)} items_start justify_start p_4>
                <ChartTooltipContent
                    label="Browser"
                    hide_label=true
                    payload={vec![ChartTooltipItem::new("Chrome", 1286., theme.chart_1)]}
                    indicator={ChartTooltipIndicator::Dot}
                    w={px(128.)}
                />
                <div absolute top={px(60.)} left={px(50.)} text_sm font_weight={FontWeight::MEDIUM}>
                    "Indicator"
                </div>
                <svg
                    path="images/chart-tooltip-indicator-arrow.svg"
                    with_transformation={Transformation::rotate(radians(-40f32.to_radians()))}
                    absolute
                    top={px(38.)}
                    left={px(30.)}
                    w={px(15.)}
                    h={px(34.)}
                    text_color={theme.foreground}
                />
            </div>
        </div>
    }
}
