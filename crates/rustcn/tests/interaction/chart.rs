//! Window tests of the chart: the container size and the tooltip on hover.

use gpui::{Modifiers, TestAppContext, VisualTestContext, div, point, prelude::*, px};
use rustcn::{
    Area, AreaChart, Bar, BarChart, ChartConfig, ChartContainer, ChartContainerChild, ChartRow,
    ChartTooltip, ChartTooltipContent, ChartTooltipItem,
};

use crate::support::{Log, measure, open_window, rerender};

fn data() -> Vec<ChartRow> {
    [("January", 186.), ("February", 305.), ("March", 237.)]
        .map(|(month, desktop)| ChartRow::new(month).value("desktop", desktop))
        .to_vec()
}

fn chart_height(
    cx: &mut TestAppContext,
    parent_width: f32,
    build: impl Fn(ChartContainer) -> ChartContainer + 'static,
) -> gpui::Pixels {
    let cx = open_window(cx, move |_, _| {
        div()
            .w(px(parent_width))
            .child(
                div()
                    .debug_selector(|| "chart".into())
                    .child(build(ChartContainer::new().id("chart").w_full())),
            )
            .into_any_element()
    });
    rerender(cx);
    cx.debug_bounds("chart")
        .expect("chart was not rendered")
        .size
        .height
}

#[gpui::test]
fn chart_is_sixteen_by_nine_of_its_width(cx: &mut TestAppContext) {
    assert_eq!(chart_height(cx, 640., |chart| chart), px(360.));
}

#[gpui::test]
fn chart_height_overrides_aspect_ratio(cx: &mut TestAppContext) {
    assert_eq!(chart_height(cx, 640., |chart| chart.h(px(250.))), px(250.));
}

#[gpui::test]
fn chart_min_height_wins_over_aspect_ratio(cx: &mut TestAppContext) {
    assert_eq!(
        chart_height(cx, 160., |chart| chart.min_h(px(200.))),
        px(200.)
    );
}

#[gpui::test]
fn area_chart_fills_its_container_height(cx: &mut TestAppContext) {
    assert_eq!(
        chart_height(cx, 640., |chart| {
            chart.h(px(250.)).child(
                AreaChart::new()
                    .data(data())
                    .child(Area::new().data_key("desktop")),
            )
        }),
        px(250.)
    );
}

fn hovered_chart(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log<String>) {
    hovered(cx, |tooltip| {
        BarChart::new()
            .data(data())
            .child(Bar::new().data_key("desktop"))
            .child(tooltip)
            .into()
    })
}

fn hovered_area_chart(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log<String>) {
    hovered(cx, |tooltip| {
        AreaChart::new()
            .data(data())
            .child(Area::new().data_key("desktop"))
            .child(tooltip)
            .into()
    })
}

fn hovered(
    cx: &mut TestAppContext,
    chart: impl Fn(ChartTooltip) -> ChartContainerChild + 'static,
) -> (&mut VisualTestContext, Log<String>) {
    let log: Log<String> = Default::default();
    let labels = log.clone();
    let cx = open_window(cx, move |_, _| {
        let labels = labels.clone();
        let tooltip = ChartTooltipContent::new().label_formatter(move |label| {
            labels.borrow_mut().push(label.to_string());
            label.to_string()
        });
        div()
            .debug_selector(|| "chart".into())
            .w(px(600.))
            .child(
                ChartContainer::new()
                    .id("hovered")
                    .config(ChartConfig::new())
                    .w(px(600.))
                    .h(px(300.))
                    .child(chart(ChartTooltip::new().content(tooltip))),
            )
            .into_any_element()
    });
    (cx, log)
}

#[gpui::test]
fn hovering_a_bar_shows_its_tooltip(cx: &mut TestAppContext) {
    let (cx, log) = hovered_chart(cx);
    let chart = cx.debug_bounds("chart").expect("chart was not rendered");
    let second_band = chart.origin + point(px(300.), px(150.));
    cx.simulate_mouse_move(second_band, None, Modifiers::none());
    rerender(cx);
    assert!(log.borrow().iter().any(|label| label == "February"));
}

#[gpui::test]
fn hovering_an_area_chart_picks_the_nearest_point(cx: &mut TestAppContext) {
    let (cx, log) = hovered_area_chart(cx);
    let chart = cx.debug_bounds("chart").expect("chart was not rendered");
    let nearer_second_point = chart.origin + point(px(180.), px(150.));
    cx.simulate_mouse_move(nearer_second_point, None, Modifiers::none());
    rerender(cx);
    assert_eq!(log.borrow().last().map(String::as_str), Some("February"));
}

#[gpui::test]
fn leaving_the_plot_hides_the_tooltip(cx: &mut TestAppContext) {
    let (cx, log) = hovered_chart(cx);
    let chart = cx.debug_bounds("chart").expect("chart was not rendered");
    cx.simulate_mouse_move(
        chart.origin + point(px(300.), px(150.)),
        None,
        Modifiers::none(),
    );
    rerender(cx);
    cx.simulate_mouse_move(
        chart.origin + point(px(1.), px(1.)),
        None,
        Modifiers::none(),
    );
    log.borrow_mut().clear();
    rerender(cx);
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn tooltip_content_is_at_least_128px_wide(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        ChartTooltipContent::new()
            .label("A")
            .payload([ChartTooltipItem::new("B", 1., gpui::black())])
            .into_any_element()
    });
    assert_eq!(size.width, px(128.));
}
