use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Which package managers are installed?";

const COMMANDS: [(&str, &str, bool); 3] = [
    ("node --version", "v24.18.0", false),
    ("npm --version", "11.6.2", false),
    ("pnpm --version", "command not found: pnpm", true),
];

const ANSWER: &str = "Node 24 and npm 11 are installed. pnpm is not.";

pub struct ToolDemo {
    tools: Vec<bool>,
    open: [bool; 3],
    answer: String,
    busy: bool,
    reply: Option<Task<()>>,
}

impl ToolDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            tools: vec![false; COMMANDS.len()],
            open: [false, false, true],
            answer: ANSWER.to_string(),
            busy: false,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.tools = Vec::new();
        self.open = [false; 3];
        self.answer = String::new();
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn tool_row(&self, ix: usize, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let (command, output, failed) = COMMANDS[ix];
        if running {
            return markup! {
                <TraceLine id={("tool-line", ix)} status={TraceStatus::Running}>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>{format!("Running {command}")}</TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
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
                        <TraceTitle>
                            {format!("{} {command}", if failed { "Failed to run" } else { "Ran" })}
                        </TraceTitle>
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

impl Render for ToolDemo {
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

async fn play(this: WeakEntity<ToolDemo>, cx: &mut AsyncApp) -> Option<()> {
    for ix in 0..COMMANDS.len() {
        update(&this, cx, |this| this.tools.push(true))?;
        wait(cx, 900).await;
        update(&this, cx, |this| this.tools[ix] = false)?;
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<ToolDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut ToolDemo),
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
