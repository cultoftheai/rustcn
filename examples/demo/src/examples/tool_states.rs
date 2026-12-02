use gpui::{AnyElement, Context, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUTS: [(&str, &str, bool); 2] = [
    (
        "Ran git status --short",
        " M app/api/chat/route.ts\n M components/chat.tsx",
        false,
    ),
    (
        "Failed to run pnpm dev",
        "Command timed out after 120 seconds.",
        true,
    ),
];

pub struct ToolStates {
    open: [bool; 2],
}

impl ToolStates {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: [false; 2] }
    }

    fn output_row(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let (title, output, failed) = OUTPUTS[ix];
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open[ix]}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open[ix] = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("tool", ix)}>
                    <TraceLine status={if failed { TraceStatus::Error } else { TraceStatus::Done }}>
                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                        <TraceTitle>{title}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock size={CodeBlockSize::Small}>
                        <CodeBlockContent wrap=true max_h={px(256.)}>{output}</CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for ToolStates {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <Trace max_w={px(384.)}>
                {self.output_row(0, cx)}
                {self.output_row(1, cx)}
                <TraceLine>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>"Denied rm -rf dist"</TraceTitle>
                </TraceLine>
                <TraceLine status={TraceStatus::Running}>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>"Running pnpm test"</TraceTitle>
                </TraceLine>
            </Trace>
        }
    }
}
