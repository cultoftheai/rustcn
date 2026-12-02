use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const STACK: &str = "TypeError: Cannot read properties of undefined (reading 'total')
    at formatInvoice (app/lib/billing.ts:42:31)
    at InvoiceRow (app/components/invoice-row.tsx:18:12)
    at renderWithHooks (node_modules/react-dom/cjs/react-dom.development.js:14985:18)
    at beginWork (node_modules/react-dom/cjs/react-dom.development.js:19049:16)
    at performUnitOfWork (node_modules/react-dom/cjs/react-dom.development.js:22776:12)
    at workLoopSync (node_modules/react-dom/cjs/react-dom.development.js:22707:5)";

struct Frame {
    line: &'static str,
    name: &'static str,
    file: &'static str,
    line_number: &'static str,
    internal: bool,
}

fn parse_frame(line: &'static str) -> Frame {
    let (name, file, line_number) = line
        .strip_prefix("at ")
        .and_then(|rest| rest.strip_suffix(')'))
        .and_then(|rest| rest.rsplit_once(" ("))
        .and_then(|(name, location)| {
            let mut parts = location.rsplitn(3, ':').skip(1);
            let line_number = parts.next()?;
            let file = parts.next()?;
            Some((name, file, line_number))
        })
        .unwrap_or_default();
    Frame {
        line,
        name,
        file,
        line_number,
        internal: line.contains("node_modules"),
    }
}

pub struct StackTraceFrames {
    stack_open: bool,
    frameworks_open: bool,
}

impl StackTraceFrames {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            stack_open: true,
            frameworks_open: false,
        }
    }
}

impl Render for StackTraceFrames {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut lines = STACK.lines().map(str::trim);
        let error = lines.next().unwrap_or_default();
        let (internal, app): (Vec<Frame>, Vec<Frame>) =
            lines.map(parse_frame).partition(|frame| frame.internal);
        let view = cx.entity();
        let theme = cx.theme();
        markup! {
            <div w_full max_w={px(384.)}>
                <Trace>
                <TraceCollapsible
                    open={self.stack_open}
                    on_open_change={set_open(view.clone(), |this| &mut this.stack_open)}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status={TraceStatus::Error}>
                            <TraceIcon>{Icon::new(IconName::CircleX)}</TraceIcon>
                            <TraceTitle>{format!("Failed: {error}")}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent flex flex_col gap_2>
                        <div
                            font_family={theme.font_mono.clone()}
                            text_size={theme.text_xs}
                            line_height={px(16.)}
                            text_color={theme.destructive}
                        >
                            {error}
                        </div>
                        <Trace>
                            for (ix, frame) in app.iter().enumerate() {
                                <TraceLine id={("frame", ix)} on_click={|_, _, _| {}}>
                                    <TraceIcon>{Icon::new(IconName::FileCode)}</TraceIcon>
                                    <TraceTitle>
                                        {format!("{} in {}:{}", frame.name, frame.file, frame.line_number)}
                                    </TraceTitle>
                                </TraceLine>
                            }
                            <TraceCollapsible
                                open={self.frameworks_open}
                                on_open_change={set_open(view, |this| &mut this.frameworks_open)}
                            >
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>{Icon::new(IconName::Layers)}</TraceIcon>
                                        <TraceTitle>{format!("{} framework frames", internal.len())}</TraceTitle>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <div
                                        id="framework-frames"
                                        flex
                                        flex_col
                                        items_start
                                        gap_1
                                        overflow_x_scroll
                                        rounded={theme.radius_md}
                                        bg={theme.muted}
                                        p_3
                                        font_family={theme.font_mono.clone()}
                                        text_size={theme.text_xs}
                                        line_height={px(16.)}
                                    >
                                        for frame in &internal {
                                            <div flex_none whitespace_nowrap>{frame.line}</div>
                                        }
                                    </div>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                </Trace>
            </div>
        }
    }
}

fn set_open(
    view: Entity<StackTraceFrames>,
    field: fn(&mut StackTraceFrames) -> &mut bool,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        view.update(cx, |this, cx| {
            *field(this) = open;
            cx.notify();
        })
    }
}
