use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct TaskData {
    id: &'static str,
    title: [&'static str; 2],
    steps: &'static [[&'static str; 2]],
}

const QUESTION: &str = "Add Open Graph metadata to the home page.";

const TASKS: [TaskData; 2] = [
    TaskData {
        id: "find",
        title: ["Finding the project files", "Found the project files"],
        steps: &[
            [
                "Searching for generateMetadata",
                "Searched for generateMetadata",
            ],
            ["Reading app/layout.tsx", "Read app/layout.tsx"],
            ["Reading app/page.tsx", "Read app/page.tsx"],
        ],
    },
    TaskData {
        id: "update",
        title: ["Updating the page metadata", "Updated the page metadata"],
        steps: &[
            ["Editing app/layout.tsx", "Edited app/layout.tsx"],
            ["Editing app/page.tsx", "Edited app/page.tsx"],
        ],
    },
];

const ANSWER: &str = "Added Open Graph defaults to app/layout.tsx and a title, description and image for the home page in app/page.tsx.";

pub struct TaskDemo {
    progress: Vec<usize>,
    open: [Option<bool>; 2],
    answer: String,
    busy: bool,
    reply: Option<Task<()>>,
}

impl TaskDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            progress: vec![3, 2],
            open: [None; 2],
            answer: ANSWER.to_string(),
            busy: false,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.progress = Vec::new();
        self.open = [None; 2];
        self.answer = String::new();
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn task_row(&self, ix: usize, done: usize, cx: &mut Context<Self>) -> AnyElement {
        let task = &TASKS[ix];
        let running = done < task.steps.len();
        let steps: Vec<AnyElement> = task.steps[..(done + 1).min(task.steps.len())]
            .iter()
            .enumerate()
            .map(|(step_ix, [running_title, done_title])| {
                let step_done = step_ix < done;
                markup! {
                    <TraceLine
                        id={(task.id, step_ix)}
                        status={if step_done { TraceStatus::Done } else { TraceStatus::Running }}
                    >
                        <TraceTitle>{if step_done { *done_title } else { *running_title }}</TraceTitle>
                    </TraceLine>
                }
                .into_any_element()
            })
            .collect();
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open[ix].unwrap_or(running)}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open[ix] = Some(open);
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("task", ix)}>
                    <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                        <TraceIcon>
                            if running {
                                <Spinner />
                            } else {
                                {Icon::new(IconName::CircleCheck)}
                            }
                        </TraceIcon>
                        <TraceTitle>{task.title[if running { 0 } else { 1 }]}</TraceTitle>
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

impl Render for TaskDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tasks: Vec<AnyElement> = self
            .progress
            .iter()
            .enumerate()
            .map(|(ix, done)| self.task_row(ix, *done, cx))
            .collect();
        let theme = cx.theme();
        markup! {
            <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                <Message align={MessageAlign::End}>
                    <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                        <BubbleContent>{QUESTION}</BubbleContent>
                    </Bubble>
                </Message>
                if !tasks.is_empty() || !self.answer.is_empty() {
                    <Message>
                        <div flex flex_col gap_4 w_full>
                            if !tasks.is_empty() {
                                <Trace>{..tasks}</Trace>
                            }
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
        }
    }
}

async fn play(this: WeakEntity<TaskDemo>, cx: &mut AsyncApp) -> Option<()> {
    for (ix, task) in TASKS.iter().enumerate() {
        for done in 0..=task.steps.len() {
            update(&this, cx, |this| {
                if done == 0 {
                    this.progress.push(0);
                } else {
                    this.progress[ix] = done;
                }
            })?;
            wait(cx, 900).await;
        }
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<TaskDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut TaskDemo),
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
