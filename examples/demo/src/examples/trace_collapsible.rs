use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TraceCollapsibleDemo {
    open: bool,
}

impl TraceCollapsibleDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for TraceCollapsibleDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)}>
                <TraceCollapsible
                    open={self.open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                            <TraceTitle>"Ran node --version"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock size={CodeBlockSize::Small}>
                            <CodeBlockContent wrap=true max_h={px(256.)}>
                                "$ node --version\nv24.18.0"
                            </CodeBlockContent>
                        </CodeBlock>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </div>
        }
    }
}
