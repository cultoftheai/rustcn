use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Migrate the dialog components to Base UI.";

const TITLE: &str = "Plan: migrate to Base UI";

const STEPS: [&str; 4] = [
    "Install @base-ui/react",
    "Replace the Radix imports",
    "Rename asChild to render",
    "Run the type checker",
];

const ANSWER: &str = "Migrated Dialog and AlertDialog. The type checker passes.";

pub struct PlanDemo {
    current: usize,
    answer: String,
    busy: bool,
    open: bool,
    reply: Option<Task<()>>,
}

impl PlanDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            current: STEPS.len(),
            answer: ANSWER.to_string(),
            busy: false,
            open: true,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.current = 0;
        self.answer = String::new();
        self.busy = true;
        self.open = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn step_line(&self, ix: usize, step: &'static str) -> AnyElement {
        let status = if ix > self.current {
            TraceStatus::Pending
        } else if ix == self.current && self.busy {
            TraceStatus::Running
        } else {
            TraceStatus::Done
        };
        let icon = if ix < self.current {
            IconName::CircleCheck
        } else if ix == self.current {
            IconName::CircleDot
        } else {
            IconName::Circle
        };
        markup! {
            <TraceLine id={("plan-step", ix)} status={status}>
                <TraceIcon>{Icon::new(icon)}</TraceIcon>
                <TraceTitle>{step}</TraceTitle>
            </TraceLine>
        }
        .into_any_element()
    }

    fn plan_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let done = self.current.min(STEPS.len());
        let running = self.busy && done < STEPS.len();
        let steps: Vec<AnyElement> = STEPS
            .iter()
            .enumerate()
            .map(|(ix, step)| self.step_line(ix, step))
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
                <TraceCollapsibleTrigger>
                    <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                        <TraceIcon>{Icon::new(IconName::Route)}</TraceIcon>
                        <TraceTitle>{TITLE}</TraceTitle>
                        <TraceDescription>{format!("{done} of {} done", STEPS.len())}</TraceDescription>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>{..steps}</Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for PlanDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let plan = self.plan_row(cx);
        let theme = cx.theme();
        markup! {
            <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                <Message align={MessageAlign::End}>
                    <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                        <BubbleContent>{QUESTION}</BubbleContent>
                    </Bubble>
                </Message>
                <Message>
                    <div flex flex_col gap_4 w_full>
                        <Trace>{plan}</Trace>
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
        }
    }
}

async fn play(this: WeakEntity<PlanDemo>, cx: &mut AsyncApp) -> Option<()> {
    for current in 1..=STEPS.len() {
        wait(cx, 1200).await;
        update(&this, cx, |this| this.current = current)?;
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<PlanDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut PlanDemo),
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
