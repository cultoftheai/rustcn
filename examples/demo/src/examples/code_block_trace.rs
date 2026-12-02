use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUT: &str = "$ node --version
v24.18.0";

const ERROR: &str = "$ pnpm dev
Error: listen EADDRINUSE: address already in use :::3000
    at Server.setupListenHandle [as _listen2] (node:net:1908:16)";

pub struct CodeBlockTrace {
    output: bool,
    error: bool,
}

impl CodeBlockTrace {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            output: true,
            error: true,
        }
    }
}

impl Render for CodeBlockTrace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(448.)}>
                <Trace>
                    <TraceCollapsible
                        open={self.output}
                        on_open_change={set_open(view.clone(), |this| &mut this.output)}
                    >
                        <TraceCollapsibleTrigger>
                            <TraceLine>
                                <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                                <TraceTitle>"Ran node --version"</TraceTitle>
                            </TraceLine>
                        </TraceCollapsibleTrigger>
                        <TraceCollapsibleContent>
                            <CodeBlock size={CodeBlockSize::Small}>
                                <CodeBlockContent wrap=true max_h={px(256.)}>{OUTPUT}</CodeBlockContent>
                            </CodeBlock>
                        </TraceCollapsibleContent>
                    </TraceCollapsible>
                    <TraceCollapsible
                        open={self.error}
                        on_open_change={set_open(view, |this| &mut this.error)}
                    >
                        <TraceCollapsibleTrigger>
                            <TraceLine status={TraceStatus::Error}>
                                <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                                <TraceTitle>"Failed to run pnpm dev"</TraceTitle>
                            </TraceLine>
                        </TraceCollapsibleTrigger>
                        <TraceCollapsibleContent>
                            <CodeBlock size={CodeBlockSize::Small} variant={CodeBlockVariant::Destructive}>
                                <CodeBlockContent wrap=true max_h={px(256.)}>{ERROR}</CodeBlockContent>
                            </CodeBlock>
                        </TraceCollapsibleContent>
                    </TraceCollapsible>
                </Trace>
            </div>
        }
    }
}

fn set_open(
    view: Entity<CodeBlockTrace>,
    field: fn(&mut CodeBlockTrace) -> &mut bool,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        view.update(cx, |this, cx| {
            *field(this) = open;
            cx.notify();
        })
    }
}
