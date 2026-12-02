use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Why does image optimization rerun on every deploy?";

const STEPS: [(&str, &str); 3] = [
    (
        "grep -rn cacheKey scripts",
        "scripts/optimize-images.ts:14:  const cacheKey = process.env.COMMIT_SHA",
    ),
    (
        "sed -n 13,15p scripts/optimize-images.ts",
        "const cacheDir = \".next/cache/images\"\nconst cacheKey = process.env.COMMIT_SHA\nconst cached = await restoreCache(cacheDir, cacheKey)",
    ),
    ("ls public/images | wc -l", "1240"),
];

const REPORT: &str = "The cache is keyed on the commit SHA, so every deploy misses it and optimizes all 1,240 images again.";

const ANSWER: &str = "Image optimization reruns because its cache is keyed on the commit SHA, which changes on every deploy. Key the cache on a hash of public/images instead, and unchanged images will be skipped.";

pub struct SubagentDemo {
    steps: usize,
    done: bool,
    open: bool,
    steps_open: [bool; 3],
    answer: String,
    busy: bool,
    reply: Option<Task<()>>,
}

impl SubagentDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            steps: STEPS.len(),
            done: true,
            open: true,
            steps_open: [false; 3],
            answer: ANSWER.to_string(),
            busy: false,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.steps = 0;
        self.done = false;
        self.open = true;
        self.steps_open = [false; 3];
        self.answer = String::new();
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn subagent_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = !self.done;
        let line = markup! {
            <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                <TraceIcon>
                    if running {
                        <Spinner />
                    } else {
                        {Icon::new(IconName::CircleCheck)}
                    }
                </TraceIcon>
                <TraceTitle>
                    {format!("{} the research subagent", if running { "Running" } else { "Ran" })}
                </TraceTitle>
            </TraceLine>
        };
        if self.steps == 0 {
            return line.into_any_element();
        }
        let steps: Vec<AnyElement> = (0..self.steps)
            .map(|ix| self.step_row(ix, running && ix + 1 == self.steps, cx))
            .collect();
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>{line}</TraceCollapsibleTrigger>
                <TraceCollapsibleContent flex flex_col gap_3 w_full>
                    <Trace>{..steps}</Trace>
                    if self.done {
                        <div>{REPORT}</div>
                    }
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn step_row(&self, ix: usize, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let (command, stdout) = STEPS[ix];
        if running {
            return markup! {
                <TraceLine id={("step-line", ix)} status={TraceStatus::Running}>
                    <TraceIcon><Spinner id={("step-spinner", ix)} /></TraceIcon>
                    <TraceTitle>{format!("Running {command}")}</TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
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
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                        <TraceTitle>{format!("Ran {command}")}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock size={CodeBlockSize::Small}>
                        <CodeBlockContent id={("step-output", ix)} wrap=true max_h={px(256.)}>
                            {stdout}
                        </CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for SubagentDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let subagent = self.subagent_row(cx);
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
                            <Trace>{subagent}</Trace>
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

async fn play(this: WeakEntity<SubagentDemo>, cx: &mut AsyncApp) -> Option<()> {
    wait(cx, 600).await;
    for _ in 0..STEPS.len() {
        update(&this, cx, |this| this.steps += 1)?;
        wait(cx, 1000).await;
    }
    update(&this, cx, |this| this.done = true)?;
    wait(cx, 400).await;
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<SubagentDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut SubagentDemo),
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
