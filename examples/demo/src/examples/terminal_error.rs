use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const LINT_OUTPUT: &str = "> acme-chat@0.1.0 lint
> eslint .

app/api/chat/route.ts
  14:7  error  'model' is assigned a value but never used  no-unused-vars

components/chat.tsx
  42:5  error  React Hook useEffect has a missing dependency: 'messages'  react-hooks/exhaustive-deps

✖ 2 problems (2 errors, 0 warnings)

 ELIFECYCLE  Command failed with exit code 1.";

pub struct TerminalError {
    open: bool,
}

impl TerminalError {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: true }
    }
}

impl Render for TerminalError {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)}>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                        <TraceTitle>"Ran pnpm install"</TraceTitle>
                    </TraceLine>
                    <TraceCollapsible
                        open={self.open}
                        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        })}
                    >
                        <TraceCollapsibleTrigger>
                            <TraceLine status={TraceStatus::Error}>
                                <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                                <TraceTitle>"pnpm lint exited with code 1"</TraceTitle>
                            </TraceLine>
                        </TraceCollapsibleTrigger>
                        <TraceCollapsibleContent>
                            <CodeBlock size={CodeBlockSize::Small}>
                                <CodeBlockContent wrap=true max_h={px(256.)}>{LINT_OUTPUT}</CodeBlockContent>
                            </CodeBlock>
                        </TraceCollapsibleContent>
                    </TraceCollapsible>
                </Trace>
            </div>
        }
    }
}
