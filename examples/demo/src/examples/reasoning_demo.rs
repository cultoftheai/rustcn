use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Why is the checkout deploy so slow?";

const REASONING: &str = "The deploy log has three phases. Install takes 38s and next build takes 52s, both normal for this repo.\n\nImage optimization takes 3m 50s. It reruns on every deploy because its cache key includes the commit hash, so the cache never hits.";

const ANSWER: &str = "Image optimization is the bottleneck. Key its cache on the lockfile and the image directory instead of the commit hash, and the deploy should take under two minutes.";

pub struct ReasoningDemo {
    reasoning: String,
    running: bool,
    answer: String,
    busy: bool,
    open: Option<bool>,
    reply: Option<Task<()>>,
}

impl ReasoningDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            reasoning: REASONING.to_string(),
            running: false,
            answer: ANSWER.to_string(),
            busy: false,
            open: Some(true),
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.reasoning = String::new();
        self.answer = String::new();
        self.running = true;
        self.busy = true;
        self.open = None;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn reasoning_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = self.running;
        let line = markup! {
            <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                <TraceTitle>{if running { "Thinking" } else { "Thought for 5s" }}</TraceTitle>
            </TraceLine>
        };
        if self.reasoning.is_empty() {
            return line.into_any_element();
        }
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open.unwrap_or(running)}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = Some(open);
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>{line}</TraceCollapsibleTrigger>
                <TraceCollapsibleContent>{self.reasoning.clone()}</TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for ReasoningDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = self.reasoning_row(cx);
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
                            <Trace>{row}</Trace>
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

async fn play(this: WeakEntity<ReasoningDemo>, cx: &mut AsyncApp) -> Option<()> {
    for word in words(REASONING) {
        update(&this, cx, |this| this.reasoning.push_str(word))?;
        wait(cx, 40).await;
    }
    update(&this, cx, |this| this.running = false)?;
    wait(cx, 400).await;
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<ReasoningDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut ReasoningDemo),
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
