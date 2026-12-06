use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const STEPS: [&str; 4] = [
    "Add a dark variant to the theme tokens",
    "Read the theme from a cookie on the server",
    "Add a toggle to the settings page",
    "Check contrast on the charts",
];

pub struct PlanDescription {
    open: bool,
}

impl PlanDescription {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: true }
    }
}

impl Render for PlanDescription {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Trace max_w={px(384.)} text_size={cx.theme().text_sm}>
                <TraceCollapsible
                    open={self.open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::Route)}</TraceIcon>
                            <TraceTitle>"Plan: add dark mode"</TraceTitle>
                            <TraceDescription>{format!("1 of {} done", STEPS.len())}</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent flex flex_col gap_3>
                        <div>"Store the theme in a cookie so the server renders the right one and the page does not flash on load."</div>
                        <Trace>
                            for (ix, step) in STEPS.iter().enumerate() {
                                <TraceLine
                                    id={("plan-description-step", ix)}
                                    status={if ix > 0 { TraceStatus::Pending } else { TraceStatus::Done }}
                                >
                                    <TraceIcon>
                                        {Icon::new(if ix == 0 { IconName::CircleCheck } else { IconName::Circle })}
                                    </TraceIcon>
                                    <TraceTitle>{*step}</TraceTitle>
                                </TraceLine>
                            }
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
    }
}
