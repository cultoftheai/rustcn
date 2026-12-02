use gpui::{Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SubagentRunning {
    open: bool,
}

impl SubagentRunning {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: true }
    }
}

impl Render for SubagentRunning {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Trace max_w={px(384.)}>
                <TraceCollapsible
                    open={self.open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status={TraceStatus::Running}>
                            <TraceIcon><Spinner /></TraceIcon>
                            <TraceTitle>"Running the research agent"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>
                            <TraceLine>
                                <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                                <TraceTitle>"Ran grep -rn cacheKey scripts"</TraceTitle>
                            </TraceLine>
                            <TraceLine status={TraceStatus::Running}>
                                <TraceIcon><Spinner /></TraceIcon>
                                <TraceTitle>"Running sed -n 13,15p scripts/optimize-images.ts"</TraceTitle>
                            </TraceLine>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
    }
}
