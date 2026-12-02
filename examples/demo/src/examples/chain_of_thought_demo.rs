use std::time::Duration;

use gpui::{
    AnyElement, App, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Why is the checkout deploy so slow?";

const STEPS: [(&str, &str); 3] = [
    (
        "Reading the build log for dpl_8Kx2",
        "Read the build log for dpl_8Kx2",
    ),
    (
        "Searching the web for next.js image cache key",
        "Searched the web for next.js image cache key",
    ),
    (
        "Searching the code for cacheKey",
        "Searched the code for cacheKey",
    ),
];

const LOG: &str = "install    41s\ncompile    38s\nimages   3m 52s";

const RESULTS: [(&str, &str); 2] = [
    (
        "Image component | nextjs.org",
        "https://nextjs.org/docs/app/api-reference/components/image",
    ),
    (
        "Build cache | vercel.com",
        "https://vercel.com/docs/deployments/troubleshoot-a-build",
    ),
];

const FILES: [&str; 2] = ["next.config.ts", "scripts/optimize-images.ts"];

const ANSWER: &str = "Image optimization takes almost four minutes because its cache key includes the commit hash. Key it on the image directory instead.";

pub struct ChainOfThoughtDemo {
    steps: Vec<bool>,
    steps_open: [bool; 3],
    summary_open: Option<bool>,
    answer: String,
    busy: bool,
    replay: Option<Task<()>>,
}

impl ChainOfThoughtDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            steps: vec![false; STEPS.len()],
            steps_open: [true, false, false],
            summary_open: None,
            answer: ANSWER.to_string(),
            busy: false,
            replay: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.steps = Vec::new();
        self.answer = String::new();
        self.summary_open = None;
        self.steps_open = [true, false, false];
        self.busy = true;
        self.replay = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn summary(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = self.busy && self.answer.is_empty();
        let steps: Vec<AnyElement> = self
            .steps
            .iter()
            .enumerate()
            .map(|(ix, running)| self.step_row(ix, *running, cx))
            .collect();
        let view = cx.entity();
        markup! {
            <Trace>
                <TraceCollapsible
                    open={self.summary_open.unwrap_or(running)}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.summary_open = Some(open);
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                            <TraceIcon>
                                if running {
                                    <Spinner />
                                } else {
                                    {Icon::new(IconName::CircleCheck)}
                                }
                            </TraceIcon>
                            <TraceTitle>
                                {if running {
                                    "Researching".to_string()
                                } else {
                                    format!("Researched in {} steps", self.steps.len())
                                }}
                            </TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{..steps}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
        .into_any_element()
    }

    fn step_row(&self, ix: usize, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let (running_title, done_title) = STEPS[ix];
        if running {
            return markup! {
                <TraceLine id={("step-line", ix)} status={TraceStatus::Running}>
                    <TraceIcon><Spinner id={("step-spinner", ix)} /></TraceIcon>
                    <TraceTitle>{running_title}</TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
        let content = step_content(ix, cx);
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.steps_open[ix]}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.steps_open[ix] = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("step", ix)}>
                    <TraceLine status={TraceStatus::Done}>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>{done_title}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>{content}</TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for ChainOfThoughtDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let summary = (!self.steps.is_empty()).then(|| self.summary(cx));
        let theme = cx.theme();
        markup! {
            <div>
                <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                    <Message align={MessageAlign::End}>
                        <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                            <BubbleContent>{QUESTION}</BubbleContent>
                        </Bubble>
                    </Message>
                    <Message>
                        <div flex flex_col gap_4 w_full>
                            if let Some(summary) = summary {
                                {summary}
                            }
                            if !self.answer.is_empty() {
                                <div>{self.answer.clone()}</div>
                            }
                        </div>
                    </Message>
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

fn step_content(ix: usize, cx: &App) -> AnyElement {
    match ix {
        0 => build_log(),
        1 => web_results(),
        _ => code_files(cx),
    }
}

fn build_log() -> AnyElement {
    markup! {
        <CodeBlock size={CodeBlockSize::Small}>
            <CodeBlockContent wrap=true max_h={px(256.)}>{LOG}</CodeBlockContent>
        </CodeBlock>
    }
    .into_any_element()
}

fn web_results() -> AnyElement {
    markup! {
        <Trace>
            for (ix, &(title, url)) in RESULTS.iter().enumerate() {
                <TraceLine id={("result", ix)} on_click={move |_, _, cx| cx.open_url(url)}>
                    <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                    <TraceTitle>{title}</TraceTitle>
                    <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
                </TraceLine>
            }
        </Trace>
    }
    .into_any_element()
}

fn code_files(cx: &App) -> AnyElement {
    let font_mono = cx.theme().font_mono.clone();
    markup! {
        <div flex flex_wrap gap_1p5>
            for file in FILES {
                <Badge variant={BadgeVariant::Secondary} font_family={font_mono.clone()}>{file}</Badge>
            }
        </div>
    }
    .into_any_element()
}

async fn play(this: WeakEntity<ChainOfThoughtDemo>, cx: &mut AsyncApp) -> Option<()> {
    for ix in 0..STEPS.len() {
        update(&this, cx, |this| this.steps.push(true))?;
        wait(cx, 900).await;
        update(&this, cx, |this| this.steps[ix] = false)?;
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<ChainOfThoughtDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut ChainOfThoughtDemo),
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
