use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TraceTurn {
    turn: bool,
    thought: bool,
    commands: bool,
    failed: bool,
}

impl TraceTurn {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            turn: true,
            thought: false,
            commands: true,
            failed: false,
        }
    }
}

impl Render for TraceTurn {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)} text_size={cx.theme().text_sm}>
                <TraceCollapsible
                    open={self.turn}
                    on_open_change={set_open(view.clone(), |this| &mut this.turn)}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status={TraceStatus::Error}>
                            <TraceTitle>"Worked for 2m 4s, 1 command failed"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent flex flex_col gap_2>
                        <Trace>
                            <TraceCollapsible
                                open={self.thought}
                                on_open_change={set_open(view.clone(), |this| &mut this.thought)}
                            >
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>{Icon::new(IconName::Brain)}</TraceIcon>
                                        <TraceTitle>"Thought"</TraceTitle>
                                        <TraceDescription>"12s"</TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    "I should check which package managers are installed before I scaffold anything."
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceCollapsible
                                open={self.commands}
                                on_open_change={set_open(view.clone(), |this| &mut this.commands)}
                            >
                                <TraceCollapsibleTrigger>
                                    <TraceLine status={TraceStatus::Error}>
                                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                                        <TraceTitle>"Ran 2 commands, 1 failed"</TraceTitle>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <Trace>
                                        <TraceLine>
                                            <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                                            <TraceTitle>"Ran node --version"</TraceTitle>
                                        </TraceLine>
                                        <TraceCollapsible
                                            open={self.failed}
                                            on_open_change={set_open(view, |this| &mut this.failed)}
                                        >
                                            <TraceCollapsibleTrigger>
                                                <TraceLine status={TraceStatus::Error}>
                                                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                                                    <TraceTitle>"Failed to run pnpm --version"</TraceTitle>
                                                </TraceLine>
                                            </TraceCollapsibleTrigger>
                                            <TraceCollapsibleContent>
                                                <CodeBlock size={CodeBlockSize::Small} variant={CodeBlockVariant::Destructive}>
                                                    <CodeBlockContent wrap=true max_h={px(256.)}>
                                                        "command not found: pnpm"
                                                    </CodeBlockContent>
                                                </CodeBlock>
                                            </TraceCollapsibleContent>
                                        </TraceCollapsible>
                                    </Trace>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                        </Trace>
                        <div>"Node is installed and pnpm is not. Reading the docs config."</div>
                        <Trace>
                            <TraceLine on_click={|_, _, _| {}}>
                                <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                                <TraceTitle>"Read apps/v4/lib/docs.ts"</TraceTitle>
                                <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
                            </TraceLine>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </div>
        }
    }
}

fn set_open(
    view: Entity<TraceTurn>,
    field: fn(&mut TraceTurn) -> &mut bool,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        view.update(cx, |this, cx| {
            *field(this) = open;
            cx.notify();
        })
    }
}
