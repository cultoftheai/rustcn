use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TraceSteps {
    outer: bool,
    search: bool,
    cache: bool,
}

impl TraceSteps {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            outer: true,
            search: false,
            cache: false,
        }
    }
}

impl Render for TraceSteps {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)}>
                <TraceCollapsible
                    open={self.outer}
                    on_open_change={set_open(view.clone(), |this| &mut this.outer)}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status={TraceStatus::Running}>
                            <TraceTitle>"Looking into the slow deploy"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>
                            <TraceCollapsible
                                open={self.search}
                                on_open_change={set_open(view.clone(), |this| &mut this.search)}
                            >
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>{Icon::new(IconName::Search)}</TraceIcon>
                                        <TraceTitle>"Searched for the checkout build log"</TraceTitle>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent flex flex_wrap gap_1p5>
                                    <Badge variant={BadgeVariant::Secondary}>"vercel.com"</Badge>
                                    <Badge variant={BadgeVariant::Secondary}>"github.com"</Badge>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceLine on_click={|_, _, _| {}}>
                                <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                                <TraceTitle>"Read the last twelve deploys"</TraceTitle>
                                <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
                            </TraceLine>
                            <TraceCollapsible
                                open={self.cache}
                                on_open_change={set_open(view, |this| &mut this.cache)}
                            >
                                <TraceCollapsibleTrigger>
                                    <TraceLine status={TraceStatus::Running}>
                                        <TraceIcon>{Icon::new(IconName::Search)}</TraceIcon>
                                        <TraceTitle>"Searching for the cache key"</TraceTitle>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <CodeBlock size={CodeBlockSize::Small}>
                                        <CodeBlockContent wrap=true max_h={px(256.)}>
                                            "cache key image optimization"
                                        </CodeBlockContent>
                                    </CodeBlock>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </div>
        }
    }
}

fn set_open(
    view: Entity<TraceSteps>,
    field: fn(&mut TraceSteps) -> &mut bool,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        view.update(cx, |this, cx| {
            *field(this) = open;
            cx.notify();
        })
    }
}
