use std::time::Duration;

use gpui::{
    AnyElement, App, AsyncApp, Context, Entity, IntoElement, Render, Task, WeakEntity, Window, div,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Reset the database and seed it.";

const COMMANDS: [&str; 2] = [
    "pnpm prisma migrate reset --skip-seed",
    "pnpm prisma db seed",
];

const DELAYS: [u64; 2] = [900, 1200];

const OUTPUT: &str = "Database reset successful

The following migrations have been applied:

migrations/
  └─ 20260912_init/
  └─ 20260920_add_profiles/";

const STACK: &str = "TypeError: Cannot read properties of undefined (reading 'email')
    at seedUsers (prisma/seed.ts:27:34)
    at main (prisma/seed.ts:51:9)
    at Module._compile (node:internal/modules/cjs/loader:1554:14)
    at Object.transformer (node_modules/tsx/dist/register.cjs:3:1104)
    at Module.load (node:internal/modules/cjs/loader:1289:32)
    at process.processTicksAndRejections (node:internal/process/task_queues:105:5)";

const ANSWER: &str = "The migrations ran, but the seed failed in seedUsers. One fixture has no profile, so profile.email is undefined.";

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
        internal: line.contains("node_modules") || line.contains("node:"),
    }
}

pub struct StackTraceDemo {
    tools: Vec<bool>,
    output_open: bool,
    stack_open: bool,
    frameworks_open: bool,
    answer: String,
    busy: bool,
    reply: Option<Task<()>>,
}

impl StackTraceDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            tools: vec![false, false],
            output_open: false,
            stack_open: true,
            frameworks_open: false,
            answer: ANSWER.to_string(),
            busy: false,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.tools = Vec::new();
        self.output_open = false;
        self.stack_open = true;
        self.frameworks_open = false;
        self.answer = String::new();
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn tool_row(&self, ix: usize, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let command = COMMANDS[ix];
        if running {
            return markup! {
                <TraceLine id={("tool-line", ix)} status={TraceStatus::Running}>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>{format!("Running {command}")}</TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
        if ix == 0 {
            self.output_row(command, cx)
        } else {
            self.stack_trace(cx)
        }
    }

    fn output_row(&self, command: &str, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.output_open}
                on_open_change={set_open(view, |this| &mut this.output_open)}
            >
                <TraceCollapsibleTrigger>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                        <TraceTitle>{format!("Ran {command}")}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock size={CodeBlockSize::Small}>
                        <CodeBlockContent wrap=true max_h={px(256.)}>{OUTPUT}</CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn stack_trace(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut lines = STACK.lines().map(str::trim);
        let error = lines.next().unwrap_or_default();
        let (internal, app): (Vec<Frame>, Vec<Frame>) =
            lines.map(parse_frame).partition(|frame| frame.internal);
        let view = cx.entity();
        let theme = cx.theme();
        markup! {
            <TraceCollapsible
                open={self.stack_open}
                on_open_change={set_open(view.clone(), |this| &mut this.stack_open)}
            >
                <TraceCollapsibleTrigger>
                    <TraceLine status={TraceStatus::Error}>
                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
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
        }
        .into_any_element()
    }
}

impl Render for StackTraceDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tools: Vec<AnyElement> = self
            .tools
            .iter()
            .enumerate()
            .map(|(ix, running)| self.tool_row(ix, *running, cx))
            .collect();
        let theme = cx.theme();
        markup! {
            <div>
                <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                    <Message align={MessageAlign::End}>
                        <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                            <BubbleContent>{QUESTION}</BubbleContent>
                        </Bubble>
                    </Message>
                    if !tools.is_empty() {
                        <Message>
                            <div flex flex_col gap_4 w_full>
                                <Trace>{..tools}</Trace>
                                if !self.answer.is_empty() {
                                    <div>{self.answer.clone()}</div>
                                }
                            </div>
                        </Message>
                    }
                    if !self.busy {
                        <div flex flex_1 items_end>
                            <Button
                                variant={ButtonVariant::Outline}
                                size={ButtonSize::Small}
                                on_click={cx.listener(|this, _, _, cx| this.replay(cx))}
                            >
                                "Replay"
                            </Button>
                        </div>
                    }
                </div>
            </div>
        }
    }
}

fn set_open(
    view: Entity<StackTraceDemo>,
    field: fn(&mut StackTraceDemo) -> &mut bool,
) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    move |open, _, cx| {
        view.update(cx, |this, cx| {
            *field(this) = open;
            cx.notify();
        })
    }
}

async fn play(this: WeakEntity<StackTraceDemo>, cx: &mut AsyncApp) -> Option<()> {
    for (ix, delay) in DELAYS.into_iter().enumerate() {
        update(&this, cx, |this| this.tools.push(true))?;
        wait(cx, delay).await;
        update(&this, cx, |this| this.tools[ix] = false)?;
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<StackTraceDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut StackTraceDemo),
) -> Option<()> {
    this.update(cx, |this, cx| {
        change(this);
        cx.notify();
    })
    .ok()
}

async fn wait(cx: &mut AsyncApp, millis: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(millis))
        .await;
}

fn words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    let mut after_space = false;
    for (index, character) in text.char_indices() {
        if character.is_whitespace() {
            after_space = true;
        } else if after_space {
            words.push(&text[start..index]);
            start = index;
            after_space = false;
        }
    }
    words.push(&text[start..]);
    words
}
