use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Why is the checkout deploy so slow?";

const REASONING: &str = "The build log shows install and compile finish in under a minute. Image optimization takes almost four, and it reruns on every deploy because the cache key includes the commit hash.";

const ANSWER: &str = "Image optimization is the bottleneck. Key its cache on the lockfile and the image directory instead of the commit hash.";

pub struct TraceThinking {
    sent: bool,
    reasoning: String,
    thinking: bool,
    answer: String,
    busy: bool,
    open: Option<bool>,
    reply: Option<Task<()>>,
}

impl TraceThinking {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            sent: false,
            reasoning: String::new(),
            thinking: false,
            answer: String::new(),
            busy: false,
            open: None,
            reply: None,
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        self.sent = true;
        self.thinking = true;
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        *self = Self {
            sent: false,
            reasoning: String::new(),
            thinking: false,
            answer: String::new(),
            busy: false,
            open: None,
            reply: None,
        };
        cx.notify();
    }

    fn thinking_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = self.thinking;
        let line = markup! {
            <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                <TraceIcon>{Icon::new(IconName::Brain)}</TraceIcon>
                <TraceTitle>{if running { "Thinking" } else { "Thought" }}</TraceTitle>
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

impl Render for TraceThinking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let thinking = self.thinking_row(cx);
        let theme = cx.theme();
        markup! {
            <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                if self.sent {
                    <Message align={MessageAlign::End}>
                        <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                            <BubbleContent>{QUESTION}</BubbleContent>
                        </Bubble>
                    </Message>
                    <Message>
                        <div flex flex_col gap_4 w_full>
                            <Trace>{thinking}</Trace>
                            if !self.answer.is_empty() {
                                <div>{self.answer.clone()}</div>
                            }
                        </div>
                    </Message>
                }
                if !self.busy {
                    <div flex mt_auto>
                        <Button
                            variant={ButtonVariant::Outline}
                            size={ButtonSize::Small}
                            on_click={cx.listener(|this, _, _, cx| {
                                if this.sent {
                                    this.reset(cx);
                                } else {
                                    this.send(cx);
                                }
                            })}
                        >
                            {if self.sent { "Reset" } else { "Send message" }}
                        </Button>
                    </div>
                }
            </div>
        }
    }
}

async fn play(this: WeakEntity<TraceThinking>, cx: &mut AsyncApp) -> Option<()> {
    for word in words(REASONING) {
        update(&this, cx, |this| this.reasoning.push_str(word))?;
        wait(cx, 60).await;
    }
    update(&this, cx, |this| this.thinking = false)?;
    wait(cx, 400).await;
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<TraceThinking>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut TraceThinking),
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
