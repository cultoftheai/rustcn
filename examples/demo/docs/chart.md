---
title: Chart
description: Beautiful charts. Built with GPUI. Copy and paste into your apps.
---

<ComponentPreview name="chart_demo" min-height="404" padding="0" theme="blue" />

Introducing Charts. A collection of chart components that you can copy and paste into your apps.

Charts are designed to look great out of the box. They work well with the other components and are fully customizable to fit your project.

## Usage

```rust
use rustcn::{
    Bar, BarChart, ChartConfig, ChartConfigItem, ChartContainer,
    ChartRow, ChartTooltip, ChartTooltipContent,
};
```

```rust
markup! {
    <ChartContainer config={config} w_full min_h={px(200.)}>
        <BarChart data={data}>
            <Bar data_key="desktop" radius={px(4.)} />
            <ChartTooltip content=<ChartTooltipContent /> />
        </BarChart>
    </ChartContainer>
}
```

## Composition

We designed the chart with composition in mind. You build a chart from its parts and only bring in the parts you need, such as `ChartTooltip`.

```rust
markup! {
    <ChartContainer config={config}>
        <BarChart data={data}>
            <Bar data_key="value" />
            <ChartTooltip content=<ChartTooltipContent /> />
        </BarChart>
    </ChartContainer>
}
```

rustcn draws the chart with GPUI. The parts follow Recharts: `BarChart`, `Bar`, `CartesianGrid` and `XAxis` keep the Recharts names and defaults.

## Your First Chart

Let's build your first chart. We'll build a bar chart, add a grid, axis, tooltip and legend.

Start by defining your data. The following data represents the number of desktop and mobile users for each month.

```rust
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
```

Note: Each `ChartRow` is one category. Use the `data_key` attribute of `Bar` to map a value of the rows to a bar.

Define your chart config. The chart config holds configuration for the chart. This is where you place human-readable strings, such as labels, icons and colors for theming.

```rust
let config = ChartConfig::new()
    .item("desktop", ChartConfigItem::new().label("Desktop").color(rgb(0x2563eb)))
    .item("mobile", ChartConfigItem::new().label("Mobile").color(rgb(0x60a5fa)));
```

Build your chart.

Important: Set a width on the `ChartContainer`. Its height is 9/16 of its width unless you set `h`; `min_h` keeps a minimum height.

<ComponentPreview name="chart_example" />

## Add a Grid

Let's add a grid to the chart. Add a `CartesianGrid` to the `BarChart`.

```rust
markup! {
    <ChartContainer config={config} w_full min_h={px(200.)}>
        <BarChart data={data}>
            <CartesianGrid />
            <Bar data_key="desktop" radius={px(4.)} />
            <Bar data_key="mobile" radius={px(4.)} />
        </BarChart>
    </ChartContainer>
}
```

<ComponentPreview name="chart_example_grid" />

## Add an Axis

To add an x-axis to the chart, we'll use the `XAxis` component.

```rust
markup! {
    <ChartContainer config={config} w_full min_h={px(200.)}>
        <BarChart data={data}>
            <CartesianGrid />
            <XAxis tick_margin={px(10.)} tick_formatter={|month: &str| month[..3].to_string()} />
            <Bar data_key="desktop" radius={px(4.)} />
            <Bar data_key="mobile" radius={px(4.)} />
        </BarChart>
    </ChartContainer>
}
```

<ComponentPreview name="chart_example_axis" />

## Add Tooltip

To add a tooltip, we'll use the `ChartTooltip` and `ChartTooltipContent` components.

```rust
markup! {
    <ChartContainer config={config} w_full min_h={px(200.)}>
        <BarChart data={data}>
            <CartesianGrid />
            <XAxis tick_margin={px(10.)} tick_formatter={|month: &str| month[..3].to_string()} />
            <ChartTooltip content=<ChartTooltipContent /> />
            <Bar data_key="desktop" radius={px(4.)} />
            <Bar data_key="mobile" radius={px(4.)} />
        </BarChart>
    </ChartContainer>
}
```

<ComponentPreview name="chart_example_tooltip" />

Hover to see the tooltips. Easy, right? Two components, and we've got a beautiful tooltip.

## Add Legend

We'll do the same for the legend. We'll use the `ChartLegend` and `ChartLegendContent` components.

```rust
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
```

<ComponentPreview name="chart_example_legend" />

Done. You've built your first chart!

## Area Chart

An `AreaChart` draws one point per row, from the left to the right edge of the plot, and one `Area` per data key. An area follows a smooth natural curve through its points. Use `stack_id` to stack areas on each other and `fill_gradient` to fill an area with a vertical gradient of its color.

```rust
markup! {
    <ChartContainer config={config} h={px(250.)} w_full>
        <AreaChart data={data}>
            <CartesianGrid />
            <XAxis tick_margin={px(8.)} min_tick_gap={px(32.)} tick_formatter={short_date} />
            <ChartTooltip cursor=false content=<ChartTooltipContent label_formatter={short_date} /> />
            <Area data_key="mobile" fill_gradient={0.8, 0.1} stack_id="a" />
            <Area data_key="desktop" fill_gradient={0.8, 0.1} stack_id="a" />
            <ChartLegend content=<ChartLegendContent /> />
        </AreaChart>
    </ChartContainer>
}
```

<ComponentPreview name="chart_area_interactive" />

## Chart Config

The chart config is where you define the labels, icons and colors for a chart. It is intentionally decoupled from chart data. This allows you to share config and color tokens between charts.

```rust
let config = ChartConfig::new().item(
    "desktop",
    ChartConfigItem::new()
        .label("Desktop")
        .icon(IconName::Monitor)
        .color(rgb(0x2563eb)),
);
```

Or give one color per theme:

```rust
let config = ChartConfig::new().item(
    "desktop",
    ChartConfigItem::new()
        .label("Desktop")
        .theme(rgb(0x2563eb), rgb(0xdc2626)),
);
```

## Theming

Charts have built-in support for theming. Use the chart tokens of the theme (recommended) or any color.

The theme has five chart colors, `chart_1` to `chart_5`. Add them to your chart config:

```rust
let config = ChartConfig::new()
    .item("desktop", ChartConfigItem::new().label("Desktop").color(cx.theme().chart_1))
    .item("mobile", ChartConfigItem::new().label("Mobile").color(cx.theme().chart_2));
```

You can also define your colors directly in the chart config. Use the color format you prefer.

```rust
let config = ChartConfig::new()
    .item("desktop", ChartConfigItem::new().color(rgb(0x2563eb)))
    .item("mobile", ChartConfigItem::new().color(hsla(220. / 360., 0.98, 0.61, 1.)))
    .item("tablet", ChartConfigItem::new().color(cx.theme().chart_2));
```

Bars, tooltip indicators and legend swatches take the color of their key from the chart config.

## Tooltip

A chart tooltip contains a label, name, indicator and value. You can use a combination of these to customize your tooltip.

<ComponentPreview name="chart_tooltip" />

You can turn on/off any of these using the `hide_label` and `hide_indicator` attributes and customize the indicator style using the `indicator` attribute.

Use `label_key` and `name_key` to use a custom key for the tooltip label and name.

```rust
markup! {
    <ChartTooltip content=<ChartTooltipContent /> />
}
```

| Attribute | Type | Description |
| --- | --- | --- |
| `label_key` | `impl Into<SharedString>` | The config or data key to use for the label. |
| `name_key` | `impl Into<SharedString>` | The config or data key to use for the name. |
| `indicator` | `ChartTooltipIndicator::Dot \| Line \| Dashed` | The indicator style for the tooltip. |
| `hide_label` | `bool` | Whether to hide the label. |
| `hide_indicator` | `bool` | Whether to hide the indicator. |

Colors are automatically referenced from the chart config.

To use a custom key for the tooltip label and names, use the `label_key` and `name_key` attributes.

```rust
let config = ChartConfig::new()
    .item("visitors", ChartConfigItem::new().label("Total Visitors"))
    .item("chrome", ChartConfigItem::new().label("Chrome").color(cx.theme().chart_1))
    .item("safari", ChartConfigItem::new().label("Safari").color(cx.theme().chart_2));

markup! {
    <ChartTooltip content=<ChartTooltipContent label_key="visitors" /> />
}
```

This will use `Total Visitors` for the label.

## Legend

You can use the `ChartLegend` and `ChartLegendContent` components to add a legend to your chart.

```rust
markup! {
    <ChartLegend content=<ChartLegendContent /> />
}
```

Colors are automatically referenced from the chart config.

To use a custom key for legend names, use the `name_key` attribute.

```rust
markup! {
    <ChartLegend content=<ChartLegendContent name_key="visitors" /> />
}
```

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `ChartContainer::id` | `impl Into<ElementId>` | The call site |
| `ChartContainer::config` | `ChartConfig` | Empty |
| `ChartContainer::child` | `BarChart` or `AreaChart` | - |
| `ChartConfig::item` | `impl Into<SharedString>, ChartConfigItem` | - |
| `ChartConfigItem::label` | `impl Into<SharedString>` | - |
| `ChartConfigItem::icon` | `IconName` | - |
| `ChartConfigItem::color` | `impl Into<Hsla>` | - |
| `ChartConfigItem::theme` | `impl Into<Hsla>, impl Into<Hsla>` | - |
| `ChartRow::new` | `impl Into<SharedString>` | - |
| `ChartRow::value` | `impl Into<SharedString>, f64` | - |
| `BarChart::data` | `impl IntoIterator<Item = ChartRow>` | Empty |
| `BarChart::margin` | `Edges<Pixels>` | 5px on every side |
| `BarChart::child` | `impl Into<BarChartChild>` | - |
| `Bar::data_key` | `impl Into<SharedString>` | - |
| `Bar::radius` | `Pixels` | `px(0.)` |
| `AreaChart::data` | `impl IntoIterator<Item = ChartRow>` | Empty |
| `AreaChart::margin` | `Edges<Pixels>` | 5px on every side |
| `AreaChart::child` | `impl Into<AreaChartChild>` | - |
| `Area::data_key` | `impl Into<SharedString>` | - |
| `Area::stack_id` | `impl Into<SharedString>` | - |
| `Area::fill_gradient` | `f32, f32` | The color, without gradient |
| `XAxis::tick_margin` | `Pixels` | `px(2.)` |
| `XAxis::min_tick_gap` | `Pixels` | `px(5.)` |
| `XAxis::tick_formatter` | `impl Fn(&str) -> String` | - |
| `ChartTooltip::content` | `ChartTooltipContent` | A default content |
| `ChartTooltip::cursor` | `bool` | `true` |
| `ChartTooltipContent::indicator` | `ChartTooltipIndicator::Dot \| Line \| Dashed` | `Dot` |
| `ChartTooltipContent::hide_label` | `bool` | `false` |
| `ChartTooltipContent::hide_indicator` | `bool` | `false` |
| `ChartTooltipContent::label_key` | `impl Into<SharedString>` | - |
| `ChartTooltipContent::name_key` | `impl Into<SharedString>` | - |
| `ChartTooltipContent::label_formatter` | `impl Fn(&str) -> String` | - |
| `ChartTooltipContent::label` | `impl Into<SharedString>` | The category inside a chart |
| `ChartTooltipContent::payload` | `impl IntoIterator<Item = ChartTooltipItem>` | The bars inside a chart |
| `ChartTooltipItem::new` | `impl Into<SharedString>, f64, impl Into<Hsla>` | - |
| `ChartLegend::content` | `ChartLegendContent` | A default content |
| `ChartLegendContent::name_key` | `impl Into<SharedString>` | - |
| `ChartLegendContent::hide_icon` | `bool` | `false` |
