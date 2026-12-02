use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SubagentDetails {
    open: bool,
}

impl SubagentDetails {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: true }
    }
}

impl Render for SubagentDetails {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let theme = cx.theme();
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
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                            <TraceTitle>"Ran the research agent"</TraceTitle>
                            <TraceDescription>"48s"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent flex flex_col gap_3>
                        <div flex flex_wrap gap_1p5>
                            <Badge variant={BadgeVariant::Secondary}>"anthropic/claude-sonnet-4.5"</Badge>
                            <Badge variant={BadgeVariant::Outline} font_family={theme.font_mono.clone()}>
                                "runCommand"
                            </Badge>
                        </div>
                        <div>"Find out why image optimization reruns on every deploy."</div>
                        <Trace>
                            <TraceLine>
                                <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                                <TraceTitle>"Ran grep -rn cacheKey scripts"</TraceTitle>
                            </TraceLine>
                            <TraceLine>
                                <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                                <TraceTitle>"Ran sed -n 13,15p scripts/optimize-images.ts"</TraceTitle>
                            </TraceLine>
                        </Trace>
                        <div>"The cache is keyed on the commit SHA."</div>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
    }
}
