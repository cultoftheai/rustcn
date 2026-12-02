use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Add dark mode to the settings page.";

const TODOS: [&str; 4] = [
    "Add a dark variant to the theme tokens",
    "Read the theme from a cookie",
    "Add a toggle to the settings page",
    "Check contrast on the charts",
];

const ANSWER: &str = "Dark mode is in. The toggle is under Settings, Appearance.";

#[derive(Clone, Copy, PartialEq)]
enum TodoStatus {
    Pending,
    InProgress,
    Completed,
}

pub struct QueueDemo {
    step: usize,
    text: String,
    busy: bool,
    to_do_open: bool,
    completed_open: bool,
    replay: Option<Task<()>>,
}

impl QueueDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            step: TODOS.len(),
            text: ANSWER.to_string(),
            busy: false,
            to_do_open: true,
            completed_open: true,
            replay: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.step = 0;
        self.text = String::new();
        self.busy = true;
        self.to_do_open = true;
        self.completed_open = true;
        self.replay = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn status(&self, ix: usize) -> TodoStatus {
        if ix < self.step {
            TodoStatus::Completed
        } else if ix == self.step {
            TodoStatus::InProgress
        } else {
            TodoStatus::Pending
        }
    }

    fn todo_lines(&self, completed: bool) -> Vec<AnyElement> {
        (0..TODOS.len())
            .filter(|&ix| (self.status(ix) == TodoStatus::Completed) == completed)
            .map(|ix| todo_line(ix, self.status(ix)))
            .collect()
    }

    fn to_do_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let todos = self.todo_lines(false);
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.to_do_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.to_do_open = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::ListTodo)}</TraceIcon>
                        <TraceTitle>{format!("{} to do", todos.len())}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>{..todos}</Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn completed_section(&self, cx: &mut Context<Self>) -> AnyElement {
        let todos = self.todo_lines(true);
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.completed_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.completed_open = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::ListChecks)}</TraceIcon>
                        <TraceTitle>{format!("{} completed", todos.len())}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>{..todos}</Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for QueueDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let completed = self.step.min(TODOS.len());
        let to_do = (completed < TODOS.len()).then(|| self.to_do_section(cx));
        let done = (completed > 0).then(|| self.completed_section(cx));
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
                        <Trace>
                            if let Some(to_do) = to_do {
                                {to_do}
                            }
                            if let Some(done) = done {
                                {done}
                            }
                        </Trace>
                        if !self.text.is_empty() {
                            <div>{self.text.clone()}</div>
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

fn todo_line(ix: usize, status: TodoStatus) -> AnyElement {
    let icon = match status {
        TodoStatus::Pending => IconName::Circle,
        TodoStatus::InProgress => IconName::CircleDot,
        TodoStatus::Completed => IconName::CircleCheck,
    };
    let running = status == TodoStatus::InProgress;
    markup! {
        <TraceLine
            id={("todo", ix)}
            status={if running { TraceStatus::Running } else { TraceStatus::Done }}
        >
            <TraceIcon>{Icon::new(icon)}</TraceIcon>
            <TraceTitle>{TODOS[ix]}</TraceTitle>
        </TraceLine>
    }
    .into_any_element()
}

async fn play(this: WeakEntity<QueueDemo>, cx: &mut AsyncApp) -> Option<()> {
    for _ in 0..TODOS.len() {
        wait(cx, 1400).await;
        update(&this, cx, |this| this.step += 1)?;
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.text.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<QueueDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut QueueDemo),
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
