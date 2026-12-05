//! The drawer of a row (shadcn `TableCellViewer`): a chart of the visitors and a form with the
//! values of the row.

use gpui::{
    App, ClickEvent, Context, Div, Edges, Entity, Focusable, FontWeight, Window, div,
    prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::{DataTable, MD, data::DOCUMENTS};

/// Visitors per month: month, desktop and mobile.
const CHART_DATA: [(&str, f64, f64); 6] = [
    ("January", 186., 80.),
    ("February", 305., 200.),
    ("March", 237., 120.),
    ("April", 73., 190.),
    ("May", 209., 130.),
    ("June", 214., 140.),
];

/// The `fillOpacity` 0.4 of the desktop area, relative to the 0.6 the chart fills with.
const DESKTOP_FILL: f32 = 0.4 / 0.6;

/// Which row the drawer shows, whether it is open, and the inputs of its form.
pub struct Viewer {
    row: usize,
    open: bool,
    header: Entity<InputState>,
    target: Entity<InputState>,
    limit: Entity<InputState>,
}

impl Viewer {
    pub fn new(cx: &mut Context<DataTable>) -> Self {
        Self {
            row: 0,
            open: false,
            header: cx.new(InputState::new),
            target: cx.new(InputState::new),
            limit: cx.new(InputState::new),
        }
    }
}

impl DataTable {
    /// Opens the drawer of the row `ix`, its form filled with the values of the row.
    pub(super) fn open_viewer(&mut self, ix: usize, cx: &mut Context<Self>) {
        let document = &DOCUMENTS[ix];
        let target = self.targets[ix].read(cx).text();
        let limit = self.limits[ix].read(cx).text();
        self.viewer.header.update(cx, |state, cx| state.set_text(document.header, cx));
        self.viewer.target.update(cx, |state, cx| state.set_text(target, cx));
        self.viewer.limit.update(cx, |state, cx| state.set_text(limit, cx));
        self.viewer.row = ix;
        self.viewer.open = true;
        cx.notify();
    }

    fn close_viewer(&mut self, cx: &mut Context<Self>) {
        self.viewer.open = false;
        cx.notify();
    }

    /// The drawer: from the right, or from the bottom without the chart below `md`.
    pub(super) fn viewer(&self, window: &Window, cx: &mut Context<Self>) -> Drawer {
        let view = cx.entity();
        let mobile = window.viewport_size().width < MD;
        let direction = if mobile {
            DrawerSwipeDirection::Down
        } else {
            DrawerSwipeDirection::Right
        };
        let text_sm = cx.theme().text_sm;
        markup! {
            <Drawer
                open={self.viewer.open}
                swipe_direction={direction}
                title={DOCUMENTS[self.viewer.row].header}
                description="Showing total visitors for the last 6 months"
                footer=<DrawerFooter>
                    <Button>"Submit"</Button>
                    <Button
                        variant={ButtonVariant::Outline}
                        on_click={cx.listener(|this, _, _, cx| this.close_viewer(cx))}
                    >
                        "Done"
                    </Button>
                </DrawerFooter>
                on_close={move |_, cx| view.update(cx, |this, cx| this.close_viewer(cx))}
            >
                <div id="viewer-content" flex flex_col flex_1 min_h_0 overflow_y_scroll gap_4 px_4 text_size={text_sm}>
                    if !mobile {
                        {visitors_chart(cx)}
                        <Separator />
                        {trend(cx)}
                        <Separator />
                    }
                    {self.form()}
                </div>
            </Drawer>
        }
    }

    fn form(&self) -> Div {
        markup! {
            <div flex flex_col gap_4>
                {field("Header", &self.viewer.header)}
                <div grid grid_cols={2} gap_4>
                    {field("Target", &self.viewer.target)}
                    {field("Limit", &self.viewer.limit)}
                </div>
            </div>
        }
    }
}

fn field(label: &'static str, state: &Entity<InputState>) -> Field {
    markup! {
        <Field gap_3>
            <FieldLabel on_click={focus(state)}>{label}</FieldLabel>
            <Input state={state} />
        </Field>
    }
}

/// Focuses the input of `state`, like a label's `htmlFor`.
fn focus(state: &Entity<InputState>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |_, window, cx| window.focus(&state.focus_handle(cx))
}

fn visitors_chart(cx: &App) -> ChartContainer {
    let primary = cx.theme().primary;
    let config = ChartConfig::new()
        .item("desktop", ChartConfigItem::new().label("Desktop").color(primary))
        .item("mobile", ChartConfigItem::new().label("Mobile").color(primary));
    let data = CHART_DATA.iter().map(|(month, desktop, mobile)| {
        ChartRow::new(*month)
            .value("desktop", *desktop)
            .value("mobile", *mobile)
    });
    let margin = Edges {
        top: px(5.),
        right: px(10.),
        bottom: px(5.),
        left: px(0.),
    };
    markup! {
        <ChartContainer config={config} w_full>
            <AreaChart data={data} margin={margin}>
                <CartesianGrid />
                <ChartTooltip
                    cursor=false
                    content=<ChartTooltipContent indicator={ChartTooltipIndicator::Dot} />
                />
                <Area data_key="mobile" stack_id="a" />
                <Area data_key="desktop" fill_gradient={DESKTOP_FILL, DESKTOP_FILL} stack_id="a" />
            </AreaChart>
        </ChartContainer>
    }
}

fn trend(cx: &App) -> Div {
    markup! {
        <div flex flex_col gap_2>
            <div flex gap_2 line_height={relative(1.)} font_weight={FontWeight::MEDIUM}>
                "Trending up by 5.2% this month"
                {Icon::new(IconName::TrendingUp)}
            </div>
            <div text_color={cx.theme().muted_foreground}>
                "Showing total visitors for the last 6 months. This is just some random text to test the layout. It spans multiple lines and should wrap around."
            </div>
        </div>
    }
}
