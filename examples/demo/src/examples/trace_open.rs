use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TraceOpen {
    first: bool,
    second: bool,
}

impl TraceOpen {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            first: true,
            second: false,
        }
    }
}

impl Render for TraceOpen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div flex flex_col items_start gap_4 w_full max_w={px(384.)}>
                <TraceCollapsible
                    open={self.first}
                    on_open_change={set_open(view.clone(), |this| &mut this.first)}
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
                <TraceCollapsible
                    open={self.second}
                    on_open_change={set_open(view, |this| &mut this.second)}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                            <TraceTitle>"Ran pnpm --version"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock size={CodeBlockSize::Small}>
                            <CodeBlockContent wrap=true max_h={px(256.)}>
                                "$ pnpm --version\n10.33.4"
                            </CodeBlockContent>
                        </CodeBlock>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <Button
                    variant={ButtonVariant::Outline}
                    size={ButtonSize::Small}
                    on_click={cx.listener(|this, _, _, cx| {
                        this.second = !this.second;
                        cx.notify();
                    })}
                >
                    if self.second { "Hide the pnpm output" } else { "Show the pnpm output" }
                </Button>
            </div>
        }
    }
}

fn set_open(
    view: Entity<TraceOpen>,
    field: fn(&mut TraceOpen) -> &mut bool,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        view.update(cx, |this, cx| {
            *field(this) = open;
            cx.notify();
        })
    }
}
