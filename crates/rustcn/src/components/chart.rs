//! shadcn `<Chart>`: bar and area charts drawn with GPUI, with their config, tooltip and legend.

use std::{cell::Cell, panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Background, Bounds, Corners, Div, Edges, ElementId, FontWeight, Hsla, Path,
    PathBuilder, Pixels, Point, ShapedLine, SharedString, Size, Stateful, StyleRefinement, TextRun,
    Window, canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, relative,
};

use crate::icon::{Icon, IconName};
use crate::theme::{ActiveTheme, Theme, ThemeMode};

mod curve;
mod geometry;

use curve::{Cubic, natural_curve};
use geometry::{
    CategoryScale, bar_bounds, bar_slots, category_at, category_x, container_height, corner_radius,
    cursor_bounds, grid_ys, nice_ticks, stack_extents, tooltip_origin, value_y, visible_ticks,
};

/// The height of the x axis under the plot (Recharts `XAxis` `height`).
const AXIS_HEIGHT: Pixels = px(30.);

/// The length of a tick line of the x axis (Recharts `tickSize`), which spaces the labels even
/// though the line is not drawn.
const TICK_SIZE: Pixels = px(6.);

/// Where the baseline of a tick label sits below its top (SVG `dy="0.71em"`).
const LABEL_DY: f32 = 0.71;

/// The opacity of an area fill (Recharts `Area` `fillOpacity`).
const FILL_OPACITY: f32 = 0.6;

/// Where the two stops of an area gradient sit, from the top to the bottom of the area.
const GRADIENT_STOPS: (f32, f32) = (0.05, 0.95);

/// The width of the line on top of an area (Recharts `Area` `strokeWidth`).
const AREA_STROKE: Pixels = px(1.);

/// The radius of the dot on an area at the hovered point (Recharts `activeDot` `r`).
const ACTIVE_DOT_RADIUS: Pixels = px(4.);

type Formatter = Rc<dyn Fn(&str) -> String>;

/// The style of the indicator of a tooltip row.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartTooltipIndicator {
    /// A 10px square.
    #[default]
    Dot,
    /// A 4px bar the height of the row.
    Line,
    /// A dashed outline the height of the row.
    Dashed,
}

/// A child of a [`BarChart`].
pub enum BarChartChild {
    Grid(CartesianGrid),
    XAxis(XAxis),
    Tooltip(ChartTooltip),
    Legend(ChartLegend),
    Bar(Bar),
}

/// A child of an [`AreaChart`].
pub enum AreaChartChild {
    Grid(CartesianGrid),
    XAxis(XAxis),
    Tooltip(ChartTooltip),
    Legend(ChartLegend),
    Area(Area),
}

/// The chart of a [`ChartContainer`].
pub enum ChartContainerChild {
    Bar(BarChart),
    Area(AreaChart),
}

/// Labels, icons and colors of the data keys (shadcn `ChartConfig`), in insertion order.
#[derive(Default, Clone)]
pub struct ChartConfig {
    items: Vec<(SharedString, ChartConfigItem)>,
}

/// The label, icon and color of one data key.
#[derive(Default, Clone)]
pub struct ChartConfigItem {
    label: Option<SharedString>,
    icon: Option<IconName>,
    color: Option<ChartColor>,
}

/// One color for both themes, or one per theme.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ChartColor {
    Fixed(Hsla),
    Themed { light: Hsla, dark: Hsla },
}

/// One category of the data: its x value and one number per data key.
#[derive(Clone)]
pub struct ChartRow {
    category: SharedString,
    values: Vec<(SharedString, f64)>,
}

/// The box of a chart: it sizes the chart (16:9 of its width unless a height is set) and holds
/// its config.
#[derive(IntoElement)]
pub struct ChartContainer {
    id: ElementId,
    config: ChartConfig,
    chart: Option<ChartContainerChild>,
    style: StyleRefinement,
}

/// A bar chart (Recharts `BarChart`): one category per row, one bar per [`Bar`] child.
pub struct BarChart {
    data: Vec<ChartRow>,
    margin: Edges<Pixels>,
    grid: Option<CartesianGrid>,
    x_axis: Option<XAxis>,
    tooltip: Option<ChartTooltip>,
    legend: Option<ChartLegend>,
    bars: Vec<Bar>,
}

/// The bars of one data key.
#[derive(Default)]
pub struct Bar {
    data_key: SharedString,
    radius: Pixels,
}

/// An area chart (Recharts `AreaChart`): one point per row, from the left to the right edge of
/// the plot, and one area per [`Area`] child.
pub struct AreaChart {
    data: Vec<ChartRow>,
    margin: Edges<Pixels>,
    grid: Option<CartesianGrid>,
    x_axis: Option<XAxis>,
    tooltip: Option<ChartTooltip>,
    legend: Option<ChartLegend>,
    areas: Vec<Area>,
}

/// The area of one data key (Recharts `Area` with `type="natural"`): a natural cubic spline
/// through its points, stroked and filled with the color of its key.
#[derive(Default)]
pub struct Area {
    data_key: SharedString,
    stack_id: Option<SharedString>,
    fill_gradient: Option<(f32, f32)>,
}

/// Horizontal lines across the plot at every value tick.
#[derive(Default)]
pub struct CartesianGrid;

/// The category labels under the bars.
pub struct XAxis {
    tick_margin: Pixels,
    min_tick_gap: Pixels,
    tick_formatter: Option<Formatter>,
}

/// Shows a tooltip with the values of the hovered category.
pub struct ChartTooltip {
    content: ChartTooltipContent,
    cursor: bool,
}

/// The panel of a tooltip: a label and one row per item.
#[derive(IntoElement, Default)]
pub struct ChartTooltipContent {
    indicator: ChartTooltipIndicator,
    hide_label: bool,
    hide_indicator: bool,
    label_key: Option<SharedString>,
    name_key: Option<SharedString>,
    label_formatter: Option<Formatter>,
    label: Option<SharedString>,
    payload: Vec<ChartTooltipItem>,
    config: ChartConfig,
    style: StyleRefinement,
}

/// One row of a tooltip: a name, a value and the color of its indicator.
#[derive(Clone)]
pub struct ChartTooltipItem {
    name: SharedString,
    value: Option<f64>,
    color: Hsla,
    data_key: SharedString,
}

/// Shows a legend under the plot.
#[derive(Default)]
pub struct ChartLegend {
    content: ChartLegendContent,
}

/// The row of a legend: a swatch and the label of each bar.
#[derive(Default)]
pub struct ChartLegendContent {
    name_key: Option<SharedString>,
    hide_icon: bool,
    style: StyleRefinement,
}

impl_styled!(ChartContainer, ChartTooltipContent, ChartLegendContent);

impl From<CartesianGrid> for BarChartChild {
    fn from(grid: CartesianGrid) -> Self {
        Self::Grid(grid)
    }
}

impl From<XAxis> for BarChartChild {
    fn from(axis: XAxis) -> Self {
        Self::XAxis(axis)
    }
}

impl From<ChartTooltip> for BarChartChild {
    fn from(tooltip: ChartTooltip) -> Self {
        Self::Tooltip(tooltip)
    }
}

impl From<ChartLegend> for BarChartChild {
    fn from(legend: ChartLegend) -> Self {
        Self::Legend(legend)
    }
}

impl From<Bar> for BarChartChild {
    fn from(bar: Bar) -> Self {
        Self::Bar(bar)
    }
}

impl From<CartesianGrid> for AreaChartChild {
    fn from(grid: CartesianGrid) -> Self {
        Self::Grid(grid)
    }
}

impl From<XAxis> for AreaChartChild {
    fn from(axis: XAxis) -> Self {
        Self::XAxis(axis)
    }
}

impl From<ChartTooltip> for AreaChartChild {
    fn from(tooltip: ChartTooltip) -> Self {
        Self::Tooltip(tooltip)
    }
}

impl From<ChartLegend> for AreaChartChild {
    fn from(legend: ChartLegend) -> Self {
        Self::Legend(legend)
    }
}

impl From<Area> for AreaChartChild {
    fn from(area: Area) -> Self {
        Self::Area(area)
    }
}

impl From<BarChart> for ChartContainerChild {
    fn from(chart: BarChart) -> Self {
        Self::Bar(chart)
    }
}

impl From<AreaChart> for ChartContainerChild {
    fn from(chart: AreaChart) -> Self {
        Self::Area(chart)
    }
}

impl ChartConfig {
    /// Creates an empty config.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the entry `key`. A second entry with the same key replaces the first.
    pub fn item(mut self, key: impl Into<SharedString>, item: ChartConfigItem) -> Self {
        let key = key.into();
        match self.items.iter_mut().find(|(existing, _)| *existing == key) {
            Some(entry) => entry.1 = item,
            None => self.items.push((key, item)),
        }
        self
    }

    /// The entry of `key`.
    fn get(&self, key: &str) -> Option<&ChartConfigItem> {
        self.items
            .iter()
            .find(|(existing, _)| existing.as_ref() == key)
            .map(|(_, item)| item)
    }

    /// The label of the entry `key`.
    fn label_of(&self, key: &str) -> Option<SharedString> {
        self.get(key).and_then(|item| item.label.clone())
    }
}

impl ChartConfigItem {
    /// Creates an entry without label, icon or color.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the human-readable label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the icon shown instead of the tooltip indicator and the legend swatch.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// One color for both themes. Replaces a `theme` color.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(ChartColor::Fixed(color.into()));
        self
    }

    /// One color per theme. Replaces a `color`.
    pub fn theme(mut self, light: impl Into<Hsla>, dark: impl Into<Hsla>) -> Self {
        self.color = Some(ChartColor::Themed {
            light: light.into(),
            dark: dark.into(),
        });
        self
    }
}

impl ChartColor {
    /// The color for the theme `mode`.
    fn resolve(&self, mode: ThemeMode) -> Hsla {
        match (*self, mode) {
            (Self::Fixed(color), _) => color,
            (Self::Themed { light, .. }, ThemeMode::Light) => light,
            (Self::Themed { dark, .. }, ThemeMode::Dark) => dark,
        }
    }
}

impl ChartRow {
    /// Creates the row of the category `category`, without values.
    pub fn new(category: impl Into<SharedString>) -> Self {
        Self {
            category: category.into(),
            values: Vec::new(),
        }
    }

    /// Sets the value of the data key `key`.
    pub fn value(mut self, key: impl Into<SharedString>, value: f64) -> Self {
        self.values.push((key.into(), value));
        self
    }

    /// The value of the data key `key`.
    fn value_of(&self, key: &str) -> Option<f64> {
        self.values
            .iter()
            .find(|(existing, _)| existing.as_ref() == key)
            .map(|(_, value)| *value)
    }
}

impl Default for ChartContainer {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl ChartContainer {
    /// Creates an empty container with an id from its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            config: ChartConfig::default(),
            chart: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the element id, which keys the measured size and the hover.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the labels, icons and colors of the data keys.
    pub fn config(mut self, config: ChartConfig) -> Self {
        self.config = config;
        self
    }

    /// Sets the chart, a [`BarChart`] or an [`AreaChart`]. A second call replaces it.
    pub fn child(mut self, chart: impl Into<ChartContainerChild>) -> Self {
        self.chart = Some(chart.into());
        self
    }
}

impl Default for BarChart {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            margin: Edges::all(px(5.)),
            grid: None,
            x_axis: None,
            tooltip: None,
            legend: None,
            bars: Vec::new(),
        }
    }
}

impl BarChart {
    /// Creates a chart without data and bars, with a 5px margin.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the rows, one per category.
    pub fn data(mut self, data: impl IntoIterator<Item = ChartRow>) -> Self {
        self.data = data.into_iter().collect();
        self
    }

    /// Replaces the whole margin. Default: 5px on every side.
    pub fn margin(mut self, margin: Edges<Pixels>) -> Self {
        self.margin = margin;
        self
    }

    /// Adds a bar, or sets the grid, the x axis, the tooltip or the legend (a second one
    /// replaces the first).
    pub fn child(mut self, child: impl Into<BarChartChild>) -> Self {
        match child.into() {
            BarChartChild::Grid(grid) => self.grid = Some(grid),
            BarChartChild::XAxis(axis) => self.x_axis = Some(axis),
            BarChartChild::Tooltip(tooltip) => self.tooltip = Some(tooltip),
            BarChartChild::Legend(legend) => self.legend = Some(legend),
            BarChartChild::Bar(bar) => self.bars.push(bar),
        }
        self
    }

    /// Adds bars, or sets the grid, the x axis, the tooltip or the legend.
    pub fn children(self, children: impl IntoIterator<Item = impl Into<BarChartChild>>) -> Self {
        children
            .into_iter()
            .fold(self, |chart, child| chart.child(child))
    }
}

impl Bar {
    /// Creates a bar without data key and without radius.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the data key whose values the bars show.
    pub fn data_key(mut self, key: impl Into<SharedString>) -> Self {
        self.data_key = key.into();
        self
    }

    /// Rounds the corners of the bars. Default: `px(0.)`.
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }
}

impl Default for AreaChart {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            margin: Edges::all(px(5.)),
            grid: None,
            x_axis: None,
            tooltip: None,
            legend: None,
            areas: Vec::new(),
        }
    }
}

impl AreaChart {
    /// Creates a chart without data and areas, with a 5px margin.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the rows, one per point.
    pub fn data(mut self, data: impl IntoIterator<Item = ChartRow>) -> Self {
        self.data = data.into_iter().collect();
        self
    }

    /// Replaces the whole margin. Default: 5px on every side.
    pub fn margin(mut self, margin: Edges<Pixels>) -> Self {
        self.margin = margin;
        self
    }

    /// Adds an area, or sets the grid, the x axis, the tooltip or the legend (a second one
    /// replaces the first). Areas are painted in child order.
    pub fn child(mut self, child: impl Into<AreaChartChild>) -> Self {
        match child.into() {
            AreaChartChild::Grid(grid) => self.grid = Some(grid),
            AreaChartChild::XAxis(axis) => self.x_axis = Some(axis),
            AreaChartChild::Tooltip(tooltip) => self.tooltip = Some(tooltip),
            AreaChartChild::Legend(legend) => self.legend = Some(legend),
            AreaChartChild::Area(area) => self.areas.push(area),
        }
        self
    }

    /// Adds areas, or sets the grid, the x axis, the tooltip or the legend.
    pub fn children(self, children: impl IntoIterator<Item = impl Into<AreaChartChild>>) -> Self {
        children
            .into_iter()
            .fold(self, |chart, child| chart.child(child))
    }
}

impl Area {
    /// Creates an area without data key, stack and gradient.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the data key whose values the area shows.
    pub fn data_key(mut self, key: impl Into<SharedString>) -> Self {
        self.data_key = key.into();
        self
    }

    /// Stacks the area on the areas before it with the same stack id. Without one, the area
    /// stands on 0.
    pub fn stack_id(mut self, id: impl Into<SharedString>) -> Self {
        self.stack_id = Some(id.into());
        self
    }

    /// Fills the area with a vertical gradient of its color, from `top` opacity at 5% of its
    /// height to `bottom` opacity at 95% (an SVG `<linearGradient>` with two stops). Without
    /// it, the area is filled with its color. Both are drawn at the 60% `fillOpacity` of
    /// Recharts.
    pub fn fill_gradient(mut self, top: f32, bottom: f32) -> Self {
        self.fill_gradient = Some((top, bottom));
        self
    }
}

impl CartesianGrid {
    /// Creates a grid.
    pub fn new() -> Self {
        Self
    }
}

impl Default for XAxis {
    fn default() -> Self {
        Self {
            tick_margin: px(2.),
            min_tick_gap: px(5.),
            tick_formatter: None,
        }
    }
}

impl XAxis {
    /// Creates an axis with the Recharts defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the space between the axis and its labels. Default: `px(2.)`.
    pub fn tick_margin(mut self, margin: Pixels) -> Self {
        self.tick_margin = margin;
        self
    }

    /// Sets the least space between two labels; labels closer than that are skipped.
    /// Default: `px(5.)`.
    pub fn min_tick_gap(mut self, gap: Pixels) -> Self {
        self.min_tick_gap = gap;
        self
    }

    /// Sets the function that turns a category into its label.
    pub fn tick_formatter(mut self, formatter: impl Fn(&str) -> String + 'static) -> Self {
        self.tick_formatter = Some(Rc::new(formatter));
        self
    }

    /// The label of `category`.
    fn label(&self, category: &SharedString) -> SharedString {
        match &self.tick_formatter {
            Some(formatter) => formatter(category).into(),
            None => category.clone(),
        }
    }
}

impl Default for ChartTooltip {
    fn default() -> Self {
        Self {
            content: ChartTooltipContent::default(),
            cursor: true,
        }
    }
}

impl ChartTooltip {
    /// Creates a tooltip with the default content and a cursor.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the content.
    pub fn content(mut self, content: ChartTooltipContent) -> Self {
        self.content = content;
        self
    }

    /// Shows the cursor at the hovered category: a muted band behind the bars of a bar chart,
    /// a vertical line in an area chart. Default: `true`.
    pub fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = cursor;
        self
    }
}

impl ChartTooltipContent {
    /// Creates a content with a dot indicator, a label and no rows.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the style of the indicators.
    pub fn indicator(mut self, indicator: ChartTooltipIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Hides the label.
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    /// Hides the indicators.
    pub fn hide_indicator(mut self, hide: bool) -> Self {
        self.hide_indicator = hide;
        self
    }

    /// Takes the label from the config entry `key`.
    pub fn label_key(mut self, key: impl Into<SharedString>) -> Self {
        self.label_key = Some(key.into());
        self
    }

    /// Takes the name of every row from the config entry `key`.
    pub fn name_key(mut self, key: impl Into<SharedString>) -> Self {
        self.name_key = Some(key.into());
        self
    }

    /// Sets the function that turns the label into its text.
    pub fn label_formatter(mut self, formatter: impl Fn(&str) -> String + 'static) -> Self {
        self.label_formatter = Some(Rc::new(formatter));
        self
    }

    /// The label when the content is shown on its own. Inside a chart, the chart sets it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The rows when the content is shown on its own. Inside a chart, the chart sets them.
    pub fn payload(mut self, payload: impl IntoIterator<Item = ChartTooltipItem>) -> Self {
        self.payload = payload.into_iter().collect();
        self
    }
}

impl ChartTooltipItem {
    /// Creates a row named `name` with `value` and an indicator in `color`.
    pub fn new(name: impl Into<SharedString>, value: f64, color: impl Into<Hsla>) -> Self {
        let name = name.into();
        Self {
            data_key: name.clone(),
            name,
            value: Some(value),
            color: color.into(),
        }
    }
}

impl ChartLegend {
    /// Creates a legend with the default content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the content.
    pub fn content(mut self, content: ChartLegendContent) -> Self {
        self.content = content;
        self
    }
}

impl ChartLegendContent {
    /// Creates a content with swatches and the labels of the bars.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes every label from the config entry `key`.
    pub fn name_key(mut self, key: impl Into<SharedString>) -> Self {
        self.name_key = Some(key.into());
        self
    }

    /// Shows swatches instead of the config icons.
    pub fn hide_icon(mut self, hide: bool) -> Self {
        self.hide_icon = hide;
        self
    }
}

impl RenderOnce for ChartContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window
            .use_keyed_state(self.id.clone(), cx, |_, _| ChartState::default())
            .read(cx)
            .clone();
        let theme = cx.theme().clone();
        let mut root = container(
            &self.id,
            container_height(&self.style, state.width.get()),
            &theme,
        );
        root.style().refine(&self.style);
        let chart = self.chart.map(|chart| {
            Cartesian::from(chart).render(&self.id, &self.config, &state, &theme, window)
        });
        root.child(width_probe(state.width)).children(chart)
    }
}

/// What a chart keeps between frames.
#[derive(Default, Clone)]
struct ChartState {
    /// The measured width of the container.
    width: Rc<Cell<Option<Pixels>>>,
    /// The bounds of the surface, in window coordinates.
    surface: Rc<Cell<Bounds<Pixels>>>,
    /// The bounds of the plot, in window coordinates.
    plot: Rc<Cell<Bounds<Pixels>>>,
    hover: Rc<Cell<Option<Hover>>>,
    /// The measured size of the tooltip panel.
    tooltip_size: Rc<Cell<Option<Size<Pixels>>>>,
}

/// The hovered category and the pointer y, in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hover {
    index: usize,
    y: Pixels,
}

/// The box of the chart: a centered row in 12px text, `height` high when set.
fn container(id: &ElementId, height: Option<Pixels>, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id.clone())
        .relative()
        .flex()
        .justify_center()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .when_some(height, |root, height| root.h(height))
}

/// Stores the width of its parent and asks for a new frame when it changed.
fn width_probe(stored: Rc<Cell<Option<Pixels>>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let changed = stored
                .get()
                .is_none_or(|width| (width - bounds.size.width).abs() >= px(0.5));
            if changed {
                stored.set(Some(bounds.size.width));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// What a chart draws for its data keys.
enum Marks {
    Bars(Vec<Bar>),
    Areas(Vec<Area>),
}

impl Marks {
    /// The data keys, in child order.
    fn keys(&self) -> Vec<SharedString> {
        match self {
            Self::Bars(bars) => bars.iter().map(|bar| bar.data_key.clone()).collect(),
            Self::Areas(areas) => areas.iter().map(|area| area.data_key.clone()).collect(),
        }
    }

    /// Bands for bars, points for areas.
    fn scale(&self) -> CategoryScale {
        match self {
            Self::Bars(_) => CategoryScale::Band,
            Self::Areas(_) => CategoryScale::Point,
        }
    }

    /// The bottom and the top of every data key at every row. Only areas stack.
    fn extents(&self, rows: &[ChartRow]) -> Vec<Vec<(f64, f64)>> {
        let values: Vec<Vec<f64>> = self
            .keys()
            .iter()
            .map(|key| {
                rows.iter()
                    .map(|row| row.value_of(key).unwrap_or(0.))
                    .collect()
            })
            .collect();
        let stack_ids: Vec<Option<&str>> = match self {
            Self::Bars(bars) => bars.iter().map(|_| None).collect(),
            Self::Areas(areas) => areas
                .iter()
                .map(|area| area.stack_id.as_ref().map(|id| id.as_ref()))
                .collect(),
        };
        stack_extents(&values, &stack_ids)
    }

    /// The color of the cursor: muted behind bars, the border color across areas.
    fn cursor_color(&self, theme: &Theme) -> Hsla {
        match self {
            Self::Bars(_) => theme.muted,
            Self::Areas(_) => theme.border,
        }
    }
}

/// The parts of a bar or an area chart.
struct Cartesian {
    data: Vec<ChartRow>,
    margin: Edges<Pixels>,
    grid: bool,
    x_axis: Option<XAxis>,
    tooltip: Option<ChartTooltip>,
    legend: Option<ChartLegend>,
    marks: Marks,
}

impl From<ChartContainerChild> for Cartesian {
    fn from(chart: ChartContainerChild) -> Self {
        match chart {
            ChartContainerChild::Bar(chart) => Self {
                data: chart.data,
                margin: chart.margin,
                grid: chart.grid.is_some(),
                x_axis: chart.x_axis,
                tooltip: chart.tooltip,
                legend: chart.legend,
                marks: Marks::Bars(chart.bars),
            },
            ChartContainerChild::Area(chart) => Self {
                data: chart.data,
                margin: chart.margin,
                grid: chart.grid.is_some(),
                x_axis: chart.x_axis,
                tooltip: chart.tooltip,
                legend: chart.legend,
                marks: Marks::Areas(chart.areas),
            },
        }
    }
}

/// The resolved color of one data key.
#[derive(Clone)]
struct Series {
    key: SharedString,
    color: Hsla,
}

/// Everything the canvas needs to draw the chart.
struct Scene {
    rows: Vec<ChartRow>,
    series: Vec<Series>,
    marks: Marks,
    extents: Vec<Vec<(f64, f64)>>,
    ticks: Vec<f64>,
    grid: bool,
    x_axis: Option<XAxis>,
    active: Option<usize>,
    cursor: bool,
    grid_color: Hsla,
    cursor_color: Hsla,
    label_color: Hsla,
    label_size: Pixels,
}

/// The fill and the line of one area.
struct AreaPaint {
    fill: Option<Path<Pixels>>,
    background: Background,
    stroke: Option<Path<Pixels>>,
    color: Hsla,
}

/// What the canvas paints, back to front.
struct ScenePaint {
    grid: Vec<Bounds<Pixels>>,
    cursor: Option<Bounds<Pixels>>,
    bars: Vec<(Bounds<Pixels>, Hsla, Pixels)>,
    areas: Vec<AreaPaint>,
    dots: Vec<(Bounds<Pixels>, Hsla)>,
    labels: Vec<(ShapedLine, Point<Pixels>, Pixels)>,
    grid_color: Hsla,
    cursor_color: Hsla,
}

impl Cartesian {
    /// The column of the surface and the legend, padded by the margin.
    fn render(
        self,
        id: &ElementId,
        config: &ChartConfig,
        state: &ChartState,
        theme: &Theme,
        window: &mut Window,
    ) -> Div {
        let series = series(config, &self.marks.keys(), theme);
        let legend = self.legend.map(|legend| {
            let content = legend.content;
            let items = legend_items(
                config,
                &series,
                content.name_key.as_ref(),
                content.hide_icon,
            );
            content.render(items, theme)
        });
        let parts = PlotParts {
            rows: self.data,
            series,
            marks: self.marks,
            grid: self.grid,
            x_axis: self.x_axis,
            tooltip: self.tooltip,
        };
        let surface = parts.surface(id, config, state, theme, window);
        div()
            .size_full()
            .flex()
            .flex_col()
            .pt(self.margin.top)
            .pr(self.margin.right)
            .pb(self.margin.bottom)
            .pl(self.margin.left)
            .child(surface)
            .children(legend)
    }
}

/// The color of each data key, in child order.
fn series(config: &ChartConfig, keys: &[SharedString], theme: &Theme) -> Vec<Series> {
    keys.iter()
        .map(|key| Series {
            key: key.clone(),
            color: bar_color(config, key, theme),
        })
        .collect()
}

/// The color of the data key `key` in the theme `mode`.
fn color_of(config: &ChartConfig, key: &str, mode: ThemeMode) -> Option<Hsla> {
    config
        .get(key)
        .and_then(|item| item.color)
        .map(|color| color.resolve(mode))
}

/// The color of the bars or the area of `key`: its config color, or the foreground color.
fn bar_color(config: &ChartConfig, key: &str, theme: &Theme) -> Hsla {
    color_of(config, key, theme.mode()).unwrap_or(theme.foreground)
}

/// The parts of a chart that the surface draws.
struct PlotParts {
    rows: Vec<ChartRow>,
    series: Vec<Series>,
    marks: Marks,
    grid: bool,
    x_axis: Option<XAxis>,
    tooltip: Option<ChartTooltip>,
}

impl PlotParts {
    /// The plot area: a canvas with the grid, the cursor, the marks and the labels, and the
    /// tooltip of the hovered category.
    fn surface(
        self,
        id: &ElementId,
        config: &ChartConfig,
        state: &ChartState,
        theme: &Theme,
        window: &mut Window,
    ) -> Stateful<Div> {
        let PlotParts {
            rows,
            series,
            marks,
            grid,
            x_axis,
            tooltip,
        } = self;
        let scale = marks.scale();
        let cursor = tooltip.as_ref().is_some_and(|tooltip| tooltip.cursor);
        let hover = tooltip.as_ref().and_then(|_| state.hover.get());
        let hover = hover.filter(|hover| hover.index < rows.len());
        let panel = tooltip.zip(hover).map(|(tooltip, hover)| {
            let plot = state.plot.get();
            let anchor = point(category_x(scale, plot, rows.len(), hover.index), hover.y);
            let row = &rows[hover.index];
            tooltip_panel(tooltip.content, row, &series, anchor, config, state, window)
        });
        let extents = marks.extents(&rows);
        let scene = Scene {
            ticks: nice_ticks(max_top(&extents)),
            active: hover.map(|hover| hover.index),
            cursor,
            cursor_color: marks.cursor_color(theme),
            rows: rows.clone(),
            series,
            marks,
            extents,
            grid,
            x_axis,
            grid_color: theme.border.opacity(0.5),
            label_color: theme.muted_foreground,
            label_size: theme.text_xs,
        };
        let root = div()
            .id(ElementId::NamedChild(
                Box::new(id.clone()),
                "surface".into(),
            ))
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(plot_canvas(scene, state.clone()));
        let root = match panel {
            Some(panel) => root.child(panel),
            None => root,
        };
        hoverable(root, rows.len(), scale, state)
    }
}

/// Tracks the hovered category, and clears it when the pointer leaves the plot.
fn hoverable(
    surface: Stateful<Div>,
    rows: usize,
    scale: CategoryScale,
    state: &ChartState,
) -> Stateful<Div> {
    let (plot, hover) = (state.plot.clone(), state.hover.clone());
    let left = state.hover.clone();
    surface
        .on_mouse_move(move |event, window, _| {
            let next = hover_at(event.position, plot.get(), rows, scale);
            if hover.get() != next {
                hover.set(next);
                window.refresh();
            }
        })
        .on_hover(move |hovered, window, _| {
            if !hovered && left.get().is_some() {
                left.set(None);
                window.refresh();
            }
        })
}

/// The category under `position` and the pointer y, or None outside the plot.
fn hover_at(
    position: Point<Pixels>,
    plot: Bounds<Pixels>,
    rows: usize,
    scale: CategoryScale,
) -> Option<Hover> {
    if position.y < plot.top() || position.y > plot.bottom() {
        return None;
    }
    category_at(scale, position.x, plot, rows).map(|index| Hover {
        index,
        y: position.y,
    })
}

/// The highest top of every data key over every row, or 0.
fn max_top(extents: &[Vec<(f64, f64)>]) -> f64 {
    extents
        .iter()
        .flatten()
        .map(|(_, top)| *top)
        .fold(0., f64::max)
}

/// The canvas that fills the surface. Its prepaint stores the surface and the plot bounds.
fn plot_canvas(scene: Scene, state: ChartState) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let plot = plot_bounds(bounds, scene.x_axis.is_some());
            state.surface.set(bounds);
            state.plot.set(plot);
            scene.layout(plot, window)
        },
        |_, paint, window, cx| paint.paint(window, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The surface without the x axis band at its bottom.
fn plot_bounds(surface: Bounds<Pixels>, x_axis: bool) -> Bounds<Pixels> {
    let mut plot = surface;
    if x_axis {
        plot.size.height = (plot.size.height - AXIS_HEIGHT).max(px(0.));
    }
    plot
}

impl Scene {
    /// Computes the rectangles and the paths, and shapes the labels.
    fn layout(&self, plot: Bounds<Pixels>, window: &mut Window) -> ScenePaint {
        let scale = self.marks.scale();
        ScenePaint {
            grid: self.grid_lines(plot),
            cursor: self
                .active
                .filter(|_| self.cursor)
                .map(|index| cursor_bounds(scale, plot, self.rows.len(), index)),
            bars: self.bars(plot),
            areas: self.areas(plot),
            dots: self.active_dots(plot),
            labels: self.labels(plot, scale, window),
            grid_color: self.grid_color,
            cursor_color: self.cursor_color,
        }
    }

    /// One 1px line per tick, when the chart has a grid.
    fn grid_lines(&self, plot: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
        if !self.grid {
            return Vec::new();
        }
        grid_ys(plot, &self.ticks)
            .into_iter()
            .map(|y| Bounds::new(point(plot.left(), y), gpui::size(plot.size.width, px(1.))))
            .collect()
    }

    /// The largest tick, the value at the top of the plot.
    fn domain_max(&self) -> f64 {
        self.ticks.last().copied().unwrap_or(0.)
    }

    /// The rectangle, color and radius of every bar above 0.
    fn bars(&self, plot: Bounds<Pixels>) -> Vec<(Bounds<Pixels>, Hsla, Pixels)> {
        let Marks::Bars(bars) = &self.marks else {
            return Vec::new();
        };
        let band = f32::from(plot.size.width) / self.rows.len().max(1) as f32;
        let slots = bar_slots(band, bars.len());
        let mut rects = Vec::new();
        for index in 0..self.rows.len() {
            for (((bar, series), extents), slot) in
                bars.iter().zip(&self.series).zip(&self.extents).zip(&slots)
            {
                let value = extents[index].1;
                if let Some(bounds) = bar_bounds(plot, index, band, *slot, value, self.domain_max())
                {
                    rects.push((bounds, series.color, corner_radius(bar.radius, bounds.size)));
                }
            }
        }
        rects
    }

    /// The fill and the line of every area, in child order.
    fn areas(&self, plot: Bounds<Pixels>) -> Vec<AreaPaint> {
        let Marks::Areas(areas) = &self.marks else {
            return Vec::new();
        };
        areas
            .iter()
            .zip(&self.series)
            .zip(&self.extents)
            .map(|((area, series), extents)| {
                let tops = self.points(plot, extents.iter().map(|(_, top)| *top));
                let bottoms = self.points(plot, extents.iter().map(|(bottom, _)| *bottom));
                AreaPaint {
                    fill: area_path(&tops, &bottoms),
                    background: area_fill(series.color, area.fill_gradient),
                    stroke: line_path(&tops),
                    color: series.color,
                }
            })
            .collect()
    }

    /// The point of each value, one per row.
    fn points(
        &self,
        plot: Bounds<Pixels>,
        values: impl Iterator<Item = f64>,
    ) -> Vec<Point<Pixels>> {
        let rows = self.rows.len();
        values
            .enumerate()
            .map(|(index, value)| {
                point(
                    category_x(CategoryScale::Point, plot, rows, index),
                    value_y(plot, value, self.domain_max()),
                )
            })
            .collect()
    }

    /// A dot on the top of every area at the hovered point.
    fn active_dots(&self, plot: Bounds<Pixels>) -> Vec<(Bounds<Pixels>, Hsla)> {
        let (Marks::Areas(_), Some(index)) = (&self.marks, self.active) else {
            return Vec::new();
        };
        let x = category_x(CategoryScale::Point, plot, self.rows.len(), index);
        self.series
            .iter()
            .zip(&self.extents)
            .map(|(series, extents)| {
                let center = point(x, value_y(plot, extents[index].1, self.domain_max()));
                (dot_bounds(center), series.color)
            })
            .collect()
    }

    /// The shaped labels that fit, with their origin and line height.
    fn labels(
        &self,
        plot: Bounds<Pixels>,
        scale: CategoryScale,
        window: &mut Window,
    ) -> Vec<(ShapedLine, Point<Pixels>, Pixels)> {
        let Some(axis) = &self.x_axis else {
            return Vec::new();
        };
        let lines: Vec<ShapedLine> = self
            .rows
            .iter()
            .map(|row| self.shape(axis.label(&row.category), window))
            .collect();
        let centers: Vec<f32> = (0..lines.len())
            .map(|index| f32::from(category_x(scale, plot, lines.len(), index)))
            .collect();
        let widths: Vec<f32> = lines.iter().map(|line| f32::from(line.width)).collect();
        let baseline = plot.bottom() + TICK_SIZE + axis.tick_margin + self.label_size * LABEL_DY;
        visible_ticks(
            &centers,
            &widths,
            f32::from(plot.left()),
            f32::from(plot.right()),
            f32::from(axis.min_tick_gap),
        )
        .into_iter()
        .map(|(index, x)| {
            let line = lines[index].clone();
            let origin = point(px(x) - line.width / 2., baseline - line.ascent);
            let height = line.ascent + line.descent;
            (line, origin, height)
        })
        .collect()
    }

    /// Shapes one label in the inherited font.
    fn shape(&self, text: SharedString, window: &Window) -> ShapedLine {
        let run = TextRun {
            len: text.len(),
            font: window.text_style().font(),
            color: self.label_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(text, self.label_size, &[run], None)
    }
}

/// The fill of an area: its color, or its gradient from top to bottom, at `FILL_OPACITY`.
fn area_fill(color: Hsla, gradient: Option<(f32, f32)>) -> Background {
    match gradient {
        None => color.opacity(FILL_OPACITY).into(),
        Some((top, bottom)) => linear_gradient(
            180.,
            linear_color_stop(color.opacity(top * FILL_OPACITY), GRADIENT_STOPS.0),
            linear_color_stop(color.opacity(bottom * FILL_OPACITY), GRADIENT_STOPS.1),
        ),
    }
}

/// The closed shape between the curve through `tops` and the curve back through `bottoms`, or
/// None with fewer than two points.
fn area_path(tops: &[Point<Pixels>], bottoms: &[Point<Pixels>]) -> Option<Path<Pixels>> {
    let reversed: Vec<Point<Pixels>> = bottoms.iter().rev().copied().collect();
    let (first, back) = (tops.first()?, reversed.first()?);
    if tops.len() < 2 {
        return None;
    }
    let mut builder = PathBuilder::fill();
    builder.move_to(*first);
    append_curve(&mut builder, tops);
    builder.line_to(*back);
    append_curve(&mut builder, &reversed);
    builder.close();
    builder.build().ok()
}

/// The 1px curve through `points`, or None with fewer than two points.
fn line_path(points: &[Point<Pixels>]) -> Option<Path<Pixels>> {
    let first = points.first()?;
    if points.len() < 2 {
        return None;
    }
    let mut builder = PathBuilder::stroke(AREA_STROKE);
    builder.move_to(*first);
    append_curve(&mut builder, points);
    builder.build().ok()
}

/// Adds the natural curve through `points`, from the first point, to the path.
fn append_curve(builder: &mut PathBuilder, points: &[Point<Pixels>]) {
    for Cubic {
        control_a,
        control_b,
        to,
    } in natural_curve(points)
    {
        builder.cubic_bezier_to(to, control_a, control_b);
    }
}

/// The square around a dot centered on `center`.
fn dot_bounds(center: Point<Pixels>) -> Bounds<Pixels> {
    let radius = point(ACTIVE_DOT_RADIUS, ACTIVE_DOT_RADIUS);
    Bounds::from_corners(center - radius, center + radius)
}

impl ScenePaint {
    /// Paints the grid, the cursor, the bars, the areas, the dots and the labels.
    fn paint(self, window: &mut Window, cx: &mut App) {
        for line in self.grid {
            window.paint_quad(fill(line, self.grid_color));
        }
        if let Some(cursor) = self.cursor {
            window.paint_quad(fill(cursor, self.cursor_color));
        }
        for (bounds, color, radius) in self.bars {
            window.paint_quad(fill(bounds, color).corner_radii(Corners::all(radius)));
        }
        for area in self.areas {
            if let Some(path) = area.fill {
                window.paint_path(path, area.background);
            }
            if let Some(path) = area.stroke {
                window.paint_path(path, area.color);
            }
        }
        for (bounds, color) in self.dots {
            window.paint_quad(fill(bounds, color).corner_radii(Corners::all(ACTIVE_DOT_RADIUS)));
        }
        for (line, origin, height) in self.labels {
            line.paint(origin, height, window, cx).ok();
        }
    }
}

/// The tooltip panel of `row` at its position in the surface, `anchor` being the hovered
/// point in window coordinates. Hidden until its size is known.
fn tooltip_panel(
    content: ChartTooltipContent,
    row: &ChartRow,
    series: &[Series],
    anchor: Point<Pixels>,
    config: &ChartConfig,
    state: &ChartState,
    window: &mut Window,
) -> AnyElement {
    let content = content.for_row(row, series, config);
    let (plot, surface) = (state.plot.get(), state.surface.get());
    let panel = div()
        .absolute()
        .child(content)
        .child(size_probe(state.tooltip_size.clone()));
    match state.tooltip_size.get() {
        Some(size) => {
            let origin = tooltip_origin(anchor, size, plot) - surface.origin;
            panel.left(origin.x).top(origin.y).into_any_element()
        }
        None => {
            window.request_animation_frame();
            panel.opacity(0.).into_any_element()
        }
    }
}

/// Stores the size of its parent and asks for a new frame when it changed.
fn size_probe(stored: Rc<Cell<Option<Size<Pixels>>>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let changed = stored.get().is_none_or(|size| {
                (size.width - bounds.size.width).abs() >= px(0.5)
                    || (size.height - bounds.size.height).abs() >= px(0.5)
            });
            if changed {
                stored.set(Some(bounds.size));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl ChartTooltipContent {
    /// The content for `row`: its category as the label and one item per bar.
    fn for_row(mut self, row: &ChartRow, series: &[Series], config: &ChartConfig) -> Self {
        self.label = Some(row.category.clone());
        self.payload = series
            .iter()
            .map(|bar| ChartTooltipItem {
                name: bar.key.clone(),
                value: row.value_of(&bar.key),
                color: bar.color,
                data_key: bar.key.clone(),
            })
            .collect();
        self.config = config.clone();
        self
    }
}

impl RenderOnce for ChartTooltipContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.payload.is_empty() {
            return div();
        }
        let theme = cx.theme();
        let nested = nests_label(self.payload.len(), self.indicator);
        let label = tooltip_label(&self);
        let mut panel = tooltip_frame(theme);
        panel.style().refine(&self.style);
        let rows = self.payload.iter().map(|item| {
            let nested_label = label.clone().filter(|_| nested).map(label_text);
            self.row(item, nested_label, theme)
        });
        let rows = div()
            .flex()
            .flex_col()
            .gap_1p5()
            .children(rows.collect::<Vec<_>>());
        panel
            .when(!nested, |panel| panel.children(label.map(label_text)))
            .child(rows)
    }
}

/// The medium text of a tooltip label.
fn label_text(label: SharedString) -> Div {
    div().font_weight(FontWeight::MEDIUM).child(label)
}

/// The panel of a tooltip: a bordered card with a shadow, at least 128px wide.
fn tooltip_frame(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w(px(128.))
        .gap_1p5()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(theme.border.opacity(0.5))
        .bg(theme.background)
        .px_2p5()
        .py_1p5()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .shadow_xl()
}

impl ChartTooltipContent {
    /// One row: the marker, then the name (under the label when it is nested) and the value.
    fn row(&self, item: &ChartTooltipItem, label: Option<Div>, theme: &Theme) -> Div {
        let key = self.name_key.as_ref().unwrap_or(&item.data_key);
        let marker = match tooltip_marker(self.config.get(key), self.hide_indicator) {
            Marker::Icon(icon) => Some(
                Icon::new(icon)
                    .size(px(10.))
                    .text_color(theme.muted_foreground)
                    .into_any_element(),
            ),
            Marker::Indicator => {
                Some(indicator(self.indicator, item.color, label.is_some()).into_any_element())
            }
            Marker::Swatch | Marker::None => None,
        };
        let names = div().flex().flex_col().gap_1p5().children(label).child(
            div()
                .text_color(theme.muted_foreground)
                .child(item_name(self, item)),
        );
        let text = div()
            .flex()
            .flex_1()
            .justify_between()
            .line_height(relative(1.))
            .map(|text| {
                if self.nests() {
                    text.items_end()
                } else {
                    text.items_center()
                }
            })
            .child(names)
            .children(item.value.map(|value| {
                div()
                    .font_family(theme.font_mono.clone())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child(format_value(value))
            }));
        div()
            .flex()
            .w_full()
            .gap_2()
            .when(self.indicator == ChartTooltipIndicator::Dot, |row| {
                row.items_center()
            })
            .children(marker)
            .child(text)
    }

    /// Whether the label moves into the row.
    fn nests(&self) -> bool {
        nests_label(self.payload.len(), self.indicator)
    }
}

/// The indicator of a tooltip row in `color`.
fn indicator(style: ChartTooltipIndicator, color: Hsla, nested: bool) -> Div {
    let base = div().flex_none().rounded(px(2.));
    match style {
        ChartTooltipIndicator::Dot => base.size(px(10.)).bg(color),
        ChartTooltipIndicator::Line => base.w_1().bg(color),
        ChartTooltipIndicator::Dashed => base
            .w(px(0.))
            .border(px(1.5))
            .border_dashed()
            .border_color(color)
            .when(nested, |indicator| indicator.my_0p5()),
    }
}

/// Whether the label moves into the row: one item with a line or dashed indicator.
fn nests_label(items: usize, indicator: ChartTooltipIndicator) -> bool {
    items == 1 && indicator != ChartTooltipIndicator::Dot
}

/// The label of a tooltip: the category, or the config label of the category or of
/// `label_key`, passed through the formatter. None when hidden, without rows, or empty.
fn tooltip_label(content: &ChartTooltipContent) -> Option<SharedString> {
    if content.hide_label {
        return None;
    }
    let first = content.payload.first()?;
    let value = match (&content.label_key, &content.label) {
        (None, Some(label)) => Some(content.config.label_of(label).unwrap_or(label.clone())),
        (key, _) => content
            .config
            .label_of(key.as_ref().unwrap_or(&first.data_key)),
    };
    let value: SharedString = match &content.label_formatter {
        Some(formatter) => formatter(value.as_ref().map_or("", |value| value.as_ref())).into(),
        None => value.unwrap_or_default(),
    };
    (!value.is_empty()).then_some(value)
}

/// The name of a tooltip row: the config label of `name_key` or of the item key, else the
/// item name.
fn item_name(content: &ChartTooltipContent, item: &ChartTooltipItem) -> SharedString {
    let key = content.name_key.as_ref().unwrap_or(&item.data_key);
    content
        .config
        .label_of(key)
        .unwrap_or_else(|| item.name.clone())
}

/// A number like `toLocaleString("en-US")`: commas every three integer digits, at most three
/// decimals.
fn format_value(value: f64) -> String {
    let thousandths = (value.abs() * 1000.).round() as u64;
    let (integer, fraction) = (thousandths / 1000, thousandths % 1000);
    let digits = integer.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    if fraction > 0 {
        grouped.push('.');
        grouped.push_str(format!("{fraction:03}").trim_end_matches('0'));
    }
    if value < 0. && thousandths > 0 {
        grouped.insert(0, '-');
    }
    grouped
}

/// What stands before the text of a tooltip row or a legend item.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Marker {
    Icon(IconName),
    Indicator,
    Swatch,
    None,
}

/// The config icon, else the indicator unless hidden.
fn tooltip_marker(item: Option<&ChartConfigItem>, hide_indicator: bool) -> Marker {
    match item.and_then(|item| item.icon) {
        Some(icon) => Marker::Icon(icon),
        None if hide_indicator => Marker::None,
        None => Marker::Indicator,
    }
}

/// The config icon unless hidden, else the swatch.
fn legend_marker(item: Option<&ChartConfigItem>, hide_icon: bool) -> Marker {
    match item.and_then(|item| item.icon) {
        Some(icon) if !hide_icon => Marker::Icon(icon),
        _ => Marker::Swatch,
    }
}

/// One item of a legend.
#[derive(Clone, Debug, PartialEq)]
struct LegendItem {
    marker: Marker,
    color: Hsla,
    label: Option<SharedString>,
}

/// One legend item per bar or area, sorted by data key like the Recharts legend
/// (`itemSorter="value"`): its marker, its color and the config label of `name_key` or of its
/// key.
fn legend_items(
    config: &ChartConfig,
    series: &[Series],
    name_key: Option<&SharedString>,
    hide_icon: bool,
) -> Vec<LegendItem> {
    let mut sorted: Vec<&Series> = series.iter().collect();
    sorted.sort_by(|a, b| a.key.cmp(&b.key));
    sorted
        .into_iter()
        .map(|bar| {
            let item = config.get(name_key.unwrap_or(&bar.key));
            LegendItem {
                marker: legend_marker(item, hide_icon),
                color: bar.color,
                label: item.and_then(|item| item.label.clone()),
            }
        })
        .collect()
}

impl ChartLegendContent {
    /// The centered row of the legend items.
    fn render(self, items: Vec<LegendItem>, theme: &Theme) -> Div {
        let mut row = div().flex().items_center().justify_center().gap_4().pt_3();
        row.style().refine(&self.style);
        row.children(items.into_iter().map(|item| legend_item(item, theme)))
    }
}

/// A legend item: the icon or the swatch, then the label.
fn legend_item(item: LegendItem, theme: &Theme) -> Div {
    let marker = match item.marker {
        Marker::Icon(icon) => Icon::new(icon)
            .size(px(12.))
            .text_color(theme.muted_foreground)
            .into_any_element(),
        _ => div()
            .size(px(8.))
            .flex_none()
            .rounded(px(2.))
            .bg(item.color)
            .into_any_element(),
    };
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .child(marker)
        .children(item.label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rgb;

    fn config() -> ChartConfig {
        ChartConfig::new()
            .item(
                "desktop",
                ChartConfigItem::new().label("Desktop").color(rgb(0x2563eb)),
            )
            .item("mobile", ChartConfigItem::new().label("Mobile"))
    }

    fn series_of(keys: &[&'static str], theme: &Theme) -> Vec<Series> {
        let keys: Vec<SharedString> = keys.iter().map(|key| SharedString::from(*key)).collect();
        series(&config(), &keys, theme)
    }

    #[test]
    fn config_items_keep_label_icon_and_color() {
        let item = ChartConfigItem::new()
            .label("Desktop")
            .icon(IconName::Monitor)
            .color(rgb(0x2563eb));
        assert_eq!(item.label, Some("Desktop".into()));
        assert_eq!(item.icon, Some(IconName::Monitor));
        assert_eq!(item.color, Some(ChartColor::Fixed(rgb(0x2563eb).into())));
        let config = ChartConfig::new()
            .item("desktop", item)
            .item("mobile", ChartConfigItem::new().label("Mobile"))
            .item("desktop", ChartConfigItem::new().label("Computer"));
        let keys: Vec<&str> = config.items.iter().map(|(key, _)| key.as_ref()).collect();
        assert_eq!(keys, ["desktop", "mobile"]);
        assert_eq!(config.label_of("desktop"), Some("Computer".into()));
        assert_eq!(config.label_of("tablet"), None);
    }

    #[test]
    fn themed_color_follows_theme_mode() {
        let (light, dark) = (rgb(0x2563eb).into(), rgb(0xdc2626).into());
        let config = ChartConfig::new()
            .item("themed", ChartConfigItem::new().theme(light, dark))
            .item(
                "last_wins",
                ChartConfigItem::new().theme(light, dark).color(light),
            );
        assert_eq!(color_of(&config, "themed", ThemeMode::Light), Some(light));
        assert_eq!(color_of(&config, "themed", ThemeMode::Dark), Some(dark));
        assert_eq!(color_of(&config, "last_wins", ThemeMode::Dark), Some(light));
        assert_eq!(color_of(&config, "missing", ThemeMode::Dark), None);
    }

    #[test]
    fn icon_replaces_indicator_and_swatch() {
        let icon = ChartConfigItem::new().icon(IconName::Monitor);
        let plain = ChartConfigItem::new();
        assert_eq!(
            tooltip_marker(Some(&icon), false),
            Marker::Icon(IconName::Monitor)
        );
        assert_eq!(
            tooltip_marker(Some(&icon), true),
            Marker::Icon(IconName::Monitor)
        );
        assert_eq!(tooltip_marker(Some(&plain), false), Marker::Indicator);
        assert_eq!(tooltip_marker(None, true), Marker::None);
        assert_eq!(
            legend_marker(Some(&icon), false),
            Marker::Icon(IconName::Monitor)
        );
        assert_eq!(legend_marker(Some(&icon), true), Marker::Swatch);
        assert_eq!(legend_marker(None, false), Marker::Swatch);
    }

    #[test]
    fn bar_color_comes_from_config_or_foreground() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(
                bar_color(&config(), "desktop", &theme),
                rgb(0x2563eb).into()
            );
            assert_eq!(bar_color(&config(), "mobile", &theme), theme.foreground);
        }
    }

    #[test]
    fn bar_chart_defaults_and_setters() {
        let chart = BarChart::new();
        assert_eq!(chart.margin, Edges::all(px(5.)));
        assert!(chart.data.is_empty() && chart.bars.is_empty());
        assert!(chart.grid.is_none() && chart.x_axis.is_none());
        assert!(chart.tooltip.is_none() && chart.legend.is_none());
        let margin = Edges {
            top: px(0.),
            right: px(12.),
            bottom: px(0.),
            left: px(12.),
        };
        let chart = BarChart::new()
            .data([ChartRow::new("January").value("desktop", 186.)])
            .margin(margin)
            .child(Bar::new().data_key("desktop").radius(px(4.)))
            .child(XAxis::new().tick_margin(px(1.)))
            .child(XAxis::new().tick_margin(px(8.)))
            .children([Bar::new().data_key("mobile")])
            .child(CartesianGrid::new())
            .child(ChartTooltip::new().content(ChartTooltipContent::new().hide_label(true)))
            .child(ChartLegend::new().content(ChartLegendContent::new().hide_icon(true)));
        assert_eq!(chart.margin, margin);
        assert_eq!(chart.data[0].category, SharedString::from("January"));
        assert_eq!(chart.data[0].value_of("desktop"), Some(186.));
        let keys: Vec<&str> = chart.bars.iter().map(|bar| bar.data_key.as_ref()).collect();
        assert_eq!(keys, ["desktop", "mobile"]);
        assert_eq!(
            (chart.bars[0].radius, chart.bars[1].radius),
            (px(4.), px(0.))
        );
        assert_eq!(chart.x_axis.map(|axis| axis.tick_margin), Some(px(8.)));
        assert!(chart.grid.is_some());
        assert!(
            chart
                .tooltip
                .is_some_and(|tooltip| tooltip.content.hide_label)
        );
        assert!(chart.legend.is_some_and(|legend| legend.content.hide_icon));
    }

    #[test]
    fn x_axis_defaults_and_setters() {
        let axis = XAxis::new();
        assert_eq!((axis.tick_margin, axis.min_tick_gap), (px(2.), px(5.)));
        assert_eq!(axis.label(&"January".into()), SharedString::from("January"));
        let axis = XAxis::new()
            .tick_margin(px(10.))
            .min_tick_gap(px(32.))
            .tick_formatter(|month| month[..3].to_string());
        assert_eq!((axis.tick_margin, axis.min_tick_gap), (px(10.), px(32.)));
        assert_eq!(axis.label(&"January".into()), SharedString::from("Jan"));
    }

    #[test]
    fn tooltip_content_defaults_and_setters() {
        let content = ChartTooltipContent::new();
        assert_eq!(content.indicator, ChartTooltipIndicator::Dot);
        assert!(!content.hide_label && !content.hide_indicator);
        assert!(content.label.is_none() && content.payload.is_empty());
        assert!(content.label_key.is_none() && content.name_key.is_none());
        assert!(content.label_formatter.is_none());
        let content = ChartTooltipContent::new()
            .indicator(ChartTooltipIndicator::Dashed)
            .hide_label(true)
            .hide_indicator(true)
            .label_key("visitors")
            .name_key("views")
            .label_formatter(|label| label.to_uppercase())
            .label("Page Views")
            .payload([ChartTooltipItem::new("Desktop", 186., rgb(0x2563eb))]);
        assert_eq!(content.indicator, ChartTooltipIndicator::Dashed);
        assert!(content.hide_label && content.hide_indicator);
        assert_eq!(content.label_key, Some("visitors".into()));
        assert_eq!(content.name_key, Some("views".into()));
        assert_eq!(content.label, Some("Page Views".into()));
        assert_eq!(content.payload.len(), 1);
        assert_eq!(content.payload[0].name, SharedString::from("Desktop"));
        assert_eq!(content.payload[0].data_key, SharedString::from("Desktop"));
        assert_eq!(content.payload[0].value, Some(186.));
        assert!(content.label_formatter.is_some());
    }

    #[test]
    fn tooltip_label_resolution() {
        let row = ChartRow::new("January").value("desktop", 186.);
        let theme = Theme::light();
        let series = series_of(&["desktop"], &theme);
        let chart = |content: ChartTooltipContent| {
            content.for_row(
                &row,
                &series,
                &config().item("January", ChartConfigItem::new()),
            )
        };
        assert_eq!(
            tooltip_label(&chart(ChartTooltipContent::new())),
            Some("January".into())
        );
        let labelled = ChartTooltipContent::new().for_row(
            &ChartRow::new("desktop").value("desktop", 1.),
            &series,
            &config(),
        );
        assert_eq!(tooltip_label(&labelled), Some("Desktop".into()));
        let keyed = chart(ChartTooltipContent::new().label_key("mobile"));
        assert_eq!(tooltip_label(&keyed), Some("Mobile".into()));
        assert_eq!(
            tooltip_label(&chart(ChartTooltipContent::new().hide_label(true))),
            None
        );
        assert_eq!(
            tooltip_label(&ChartTooltipContent::new().label("Alone")),
            None
        );
        let formatted =
            chart(ChartTooltipContent::new().label_formatter(|label| format!("{label}, 2024")));
        assert_eq!(tooltip_label(&formatted), Some("January, 2024".into()));
        let empty = chart(ChartTooltipContent::new().label_key("missing"));
        assert_eq!(tooltip_label(&empty), None);
    }

    #[test]
    fn tooltip_item_names_use_name_key_or_config() {
        let theme = Theme::light();
        let row = ChartRow::new("January").value("desktop", 186.);
        let config = config().item("views", ChartConfigItem::new().label("Page Views"));
        let series = series_of(&["desktop", "tablet"], &theme);
        let content = ChartTooltipContent::new().for_row(&row, &series, &config);
        let names: Vec<SharedString> = content
            .payload
            .iter()
            .map(|item| item_name(&content, item))
            .collect();
        assert_eq!(names, ["Desktop", "tablet"].map(SharedString::from));
        assert_eq!(content.payload[1].value, None);
        let content = ChartTooltipContent::new()
            .name_key("views")
            .for_row(&row, &series, &config);
        assert_eq!(
            item_name(&content, &content.payload[1]),
            SharedString::from("Page Views")
        );
        let alone = ChartTooltipContent::new();
        let item = ChartTooltipItem::new("Chrome", 1286., theme.chart_1);
        assert_eq!(item_name(&alone, &item), SharedString::from("Chrome"));
    }

    #[test]
    fn format_value_groups_thousands() {
        let cases = [
            (186., "186"),
            (1286., "1,286"),
            (12486., "12,486"),
            (1234.5678, "1,234.568"),
            (0.5, "0.5"),
            (-1000., "-1,000"),
            (0., "0"),
        ];
        for (value, text) in cases {
            assert_eq!(format_value(value), text, "{value}");
        }
    }

    #[test]
    fn label_nests_for_a_single_line_or_dashed_item() {
        assert!(nests_label(1, ChartTooltipIndicator::Line));
        assert!(nests_label(1, ChartTooltipIndicator::Dashed));
        assert!(!nests_label(1, ChartTooltipIndicator::Dot));
        assert!(!nests_label(2, ChartTooltipIndicator::Line));
    }

    #[test]
    fn legend_items_follow_bars_and_config() {
        let theme = Theme::light();
        let config = config()
            .item(
                "mobile",
                ChartConfigItem::new()
                    .label("Mobile")
                    .icon(IconName::Monitor),
            )
            .item("visitors", ChartConfigItem::new().label("Visitors"));
        let keys = ["desktop", "mobile", "tablet"].map(SharedString::from);
        let series = series(&config, &keys, &theme);
        let items = legend_items(&config, &series, None, false);
        assert_eq!(
            items,
            vec![
                LegendItem {
                    marker: Marker::Swatch,
                    color: rgb(0x2563eb).into(),
                    label: Some("Desktop".into())
                },
                LegendItem {
                    marker: Marker::Icon(IconName::Monitor),
                    color: theme.foreground,
                    label: Some("Mobile".into())
                },
                LegendItem {
                    marker: Marker::Swatch,
                    color: theme.foreground,
                    label: None
                },
            ]
        );
        let swatches = legend_items(&config, &series, None, true);
        assert_eq!(swatches[1].marker, Marker::Swatch);
        let named = legend_items(&config, &series, Some(&"visitors".into()), false);
        assert!(
            named
                .iter()
                .all(|item| item.label == Some("Visitors".into()))
        );
    }

    #[test]
    fn container_defaults_and_setters() {
        let container = ChartContainer::new();
        assert!(matches!(container.id, ElementId::CodeLocation(_)));
        assert!(container.config.items.is_empty() && container.chart.is_none());
        let container = ChartContainer::new()
            .id("sales")
            .config(config())
            .child(BarChart::new())
            .child(BarChart::new().child(Bar::new()));
        assert_eq!(container.id, ElementId::from("sales"));
        assert_eq!(container.config.items.len(), 2);
        assert!(matches!(
            container.chart,
            Some(ChartContainerChild::Bar(chart)) if chart.bars.len() == 1
        ));
        let container = ChartContainer::new().child(AreaChart::new().child(Area::new()));
        assert!(matches!(
            container.chart,
            Some(ChartContainerChild::Area(chart)) if chart.areas.len() == 1
        ));
    }

    #[test]
    fn area_chart_defaults_and_setters() {
        let chart = AreaChart::new();
        assert_eq!(chart.margin, Edges::all(px(5.)));
        assert!(chart.data.is_empty() && chart.areas.is_empty());
        assert!(chart.grid.is_none() && chart.x_axis.is_none());
        assert!(chart.tooltip.is_none() && chart.legend.is_none());
        let chart = AreaChart::new()
            .data([ChartRow::new("2024-04-01").value("desktop", 222.)])
            .margin(Edges::all(px(0.)))
            .child(Area::new().data_key("mobile").stack_id("a"))
            .children([Area::new().data_key("desktop").fill_gradient(1., 0.1)])
            .child(CartesianGrid::new())
            .child(XAxis::new().min_tick_gap(px(32.)))
            .child(ChartTooltip::new().cursor(false))
            .child(ChartLegend::new());
        assert_eq!(chart.margin, Edges::all(px(0.)));
        assert_eq!(chart.data.len(), 1);
        let keys: Vec<&str> = chart
            .areas
            .iter()
            .map(|area| area.data_key.as_ref())
            .collect();
        assert_eq!(keys, ["mobile", "desktop"]);
        assert_eq!(chart.areas[0].stack_id, Some("a".into()));
        assert_eq!(chart.areas[0].fill_gradient, None);
        assert_eq!(chart.areas[1].stack_id, None);
        assert_eq!(chart.areas[1].fill_gradient, Some((1., 0.1)));
        assert!(chart.grid.is_some() && chart.legend.is_some());
        assert_eq!(chart.x_axis.map(|axis| axis.min_tick_gap), Some(px(32.)));
        assert!(chart.tooltip.is_some_and(|tooltip| !tooltip.cursor));
    }

    #[test]
    fn legend_items_are_sorted_by_data_key() {
        let theme = Theme::light();
        let series = series_of(&["mobile", "desktop"], &theme);
        let labels: Vec<Option<SharedString>> = legend_items(&config(), &series, None, false)
            .into_iter()
            .map(|item| item.label)
            .collect();
        assert_eq!(labels, [Some("Desktop".into()), Some("Mobile".into())]);
    }

    #[test]
    fn tooltip_shows_cursor_by_default() {
        assert!(ChartTooltip::new().cursor);
        assert!(!ChartTooltip::new().cursor(false).cursor);
    }

    #[test]
    fn stacked_areas_extend_the_value_domain() {
        let rows = [
            ChartRow::new("2024-04-01")
                .value("desktop", 222.)
                .value("mobile", 150.),
            ChartRow::new("2024-04-02")
                .value("desktop", 97.)
                .value("mobile", 180.),
        ];
        let stacked = Marks::Areas(vec![
            Area::new().data_key("mobile").stack_id("a"),
            Area::new().data_key("desktop").stack_id("a"),
        ]);
        let extents = stacked.extents(&rows);
        assert_eq!(extents[1], vec![(150., 372.), (180., 277.)]);
        assert_eq!(max_top(&extents), 372.);
        let bars = Marks::Bars(vec![
            Bar::new().data_key("mobile"),
            Bar::new().data_key("desktop"),
        ]);
        assert_eq!(max_top(&bars.extents(&rows)), 222.);
        assert_eq!(stacked.scale(), CategoryScale::Point);
        assert_eq!(bars.scale(), CategoryScale::Band);
    }

    #[test]
    fn area_fill_applies_recharts_fill_opacity() {
        let color: Hsla = rgb(0x2563eb).into();
        assert_eq!(area_fill(color, None), color.opacity(0.6).into());
        let expected = linear_gradient(
            180.,
            linear_color_stop(color.opacity(0.8 * 0.6), 0.05),
            linear_color_stop(color.opacity(0.1 * 0.6), 0.95),
        );
        assert_eq!(area_fill(color, Some((0.8, 0.1))), expected);
    }

    #[test]
    fn area_cursor_uses_the_border_color() {
        let theme = Theme::light();
        assert_eq!(Marks::Areas(Vec::new()).cursor_color(&theme), theme.border);
        assert_eq!(Marks::Bars(Vec::new()).cursor_color(&theme), theme.muted);
    }

    #[test]
    fn area_paths_need_two_points() {
        let points = [point(px(0.), px(10.)), point(px(10.), px(5.))];
        let bottoms = [point(px(0.), px(20.)), point(px(10.), px(20.))];
        assert!(area_path(&points, &bottoms).is_some());
        assert!(line_path(&points).is_some());
        assert!(area_path(&points[..1], &bottoms[..1]).is_none());
        assert!(line_path(&[]).is_none());
    }

    #[test]
    fn active_dot_is_8px_around_its_center() {
        assert_eq!(
            dot_bounds(point(px(20.), px(30.))),
            Bounds::from_corners(point(px(16.), px(26.)), point(px(24.), px(34.)))
        );
    }
}
