use std::{collections::HashSet, time::Duration};

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, SharedString, Task, WeakEntity, Window,
    div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Run the checkout tests.";

const COMMAND: &str = "pnpm test checkout";

const ANSWER: &str = "One test failed. The payment client does not retry a declined card, so the second charge attempt never happens.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum TestStatus {
    Passed,
    Failed,
    Skipped,
}

struct Test {
    name: &'static str,
    status: TestStatus,
    error: Option<&'static str>,
}

const fn passed(name: &'static str) -> Test {
    Test {
        name,
        status: TestStatus::Passed,
        error: None,
    }
}

const fn failed(name: &'static str, error: &'static str) -> Test {
    Test {
        name,
        status: TestStatus::Failed,
        error: Some(error),
    }
}

struct Suite {
    name: &'static str,
    tests: &'static [Test],
}

const SUITES: [Suite; 2] = [
    Suite {
        name: "cart.test.ts",
        tests: &[
            passed("adds an item"),
            passed("removes an item"),
            passed("applies a discount code"),
        ],
    },
    Suite {
        name: "payment.test.ts",
        tests: &[
            passed("charges the saved card"),
            failed(
                "retries a declined card",
                "Expected 2 charge attempts, received 1\n\n  at Object.<anonymous> (src/payment.test.ts:58:22)",
            ),
        ],
    },
];

pub struct TestResultsDemo {
    running: bool,
    answer: String,
    busy: bool,
    run_open: bool,
    suites_open: [bool; 2],
    tests_open: HashSet<&'static str>,
    replay: Option<Task<()>>,
}

impl TestResultsDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self::finished()
    }

    fn finished() -> Self {
        Self {
            running: false,
            answer: ANSWER.to_string(),
            busy: false,
            run_open: true,
            suites_open: [false, true],
            tests_open: HashSet::from(["retries a declined card"]),
            replay: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        *self = Self {
            running: true,
            answer: String::new(),
            busy: true,
            ..Self::finished()
        };
        self.replay = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn run_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let counts = count(SUITES.iter().flat_map(|suite| suite.tests));
        let suites: Vec<AnyElement> = (0..SUITES.len()).map(|ix| self.suite_row(ix, cx)).collect();
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.run_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.run_open = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>
                    <TraceLine status={status(&counts)}>
                        <TraceIcon>{Icon::new(IconName::FlaskConical)}</TraceIcon>
                        <TraceTitle>{format!("Ran {}", format_counts(&counts))}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>{..suites}</Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn suite_row(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let suite = &SUITES[ix];
        let counts = count(suite.tests);
        let tests: Vec<AnyElement> = suite
            .tests
            .iter()
            .map(|test| self.test_row(test, cx))
            .collect();
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.suites_open[ix]}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.suites_open[ix] = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={SharedString::from(format!("suite-{}", suite.name))}>
                    <TraceLine status={status(&counts)}>
                        <TraceIcon>{Icon::new(IconName::FileCode)}</TraceIcon>
                        <TraceTitle>{format!("{}, {}", suite.name, format_counts(&counts))}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>{..tests}</Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn test_row(&self, test: &'static Test, cx: &mut Context<Self>) -> AnyElement {
        match (test.status, test.error) {
            (TestStatus::Failed, Some(error)) => self.failed_test_row(test.name, error, cx),
            _ => plain_test_row(test),
        }
    }

    fn failed_test_row(
        &self,
        name: &'static str,
        error: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.tests_open.contains(name)}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    if open {
                        this.tests_open.insert(name);
                    } else {
                        this.tests_open.remove(name);
                    }
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={SharedString::from(format!("test-{name}"))}>
                    <TraceLine status={TraceStatus::Error}>
                        <TraceIcon>{Icon::new(IconName::X)}</TraceIcon>
                        <TraceTitle>{name}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock size={CodeBlockSize::Small}>
                        <CodeBlockContent wrap=true max_h={px(256.)}>{error}</CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for TestResultsDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = if self.running {
            running_row()
        } else {
            self.run_row(cx)
        };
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
        }
    }
}

fn running_row() -> AnyElement {
    markup! {
        <TraceLine status={TraceStatus::Running}>
            <TraceIcon>{Icon::new(IconName::FlaskConical)}</TraceIcon>
            <TraceTitle>{format!("Running {COMMAND}")}</TraceTitle>
        </TraceLine>
    }
    .into_any_element()
}

struct Counts {
    total: usize,
    failed: usize,
    skipped: usize,
}

fn count<'a>(tests: impl IntoIterator<Item = &'a Test>) -> Counts {
    let mut counts = Counts {
        total: 0,
        failed: 0,
        skipped: 0,
    };
    for test in tests {
        counts.total += 1;
        match test.status {
            TestStatus::Passed => {}
            TestStatus::Failed => counts.failed += 1,
            TestStatus::Skipped => counts.skipped += 1,
        }
    }
    counts
}

fn format_counts(counts: &Counts) -> String {
    let mut text = format!("{} tests", counts.total);
    if counts.failed > 0 {
        text.push_str(&format!(", {} failed", counts.failed));
    }
    if counts.skipped > 0 {
        text.push_str(&format!(", {} skipped", counts.skipped));
    }
    text
}

fn status(counts: &Counts) -> TraceStatus {
    if counts.failed > 0 {
        TraceStatus::Error
    } else {
        TraceStatus::Done
    }
}

fn plain_test_row(test: &Test) -> AnyElement {
    let skipped = test.status == TestStatus::Skipped;
    markup! {
        <TraceLine id={SharedString::from(format!("test-{}", test.name))}>
            <TraceIcon>
                {Icon::new(if skipped { IconName::CircleDashed } else { IconName::Check })}
            </TraceIcon>
            <TraceTitle>
                {if skipped { format!("Skipped {}", test.name) } else { test.name.to_string() }}
            </TraceTitle>
        </TraceLine>
    }
    .into_any_element()
}

async fn play(this: WeakEntity<TestResultsDemo>, cx: &mut AsyncApp) -> Option<()> {
    wait(cx, 1500).await;
    update(&this, cx, |this| this.running = false)?;
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<TestResultsDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut TestResultsDemo),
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
