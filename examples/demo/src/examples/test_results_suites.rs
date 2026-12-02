use std::collections::HashSet;

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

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

const fn skipped(name: &'static str) -> Test {
    Test {
        name,
        status: TestStatus::Skipped,
        error: None,
    }
}

struct Suite {
    name: &'static str,
    tests: &'static [Test],
}

const SUITES: [Suite; 3] = [
    Suite {
        name: "auth.test.ts",
        tests: &[
            passed("logs in with valid credentials"),
            passed("rejects an invalid password"),
            passed("refreshes an expired token"),
        ],
    },
    Suite {
        name: "user-api.test.ts",
        tests: &[
            passed("creates a user"),
            failed(
                "updates a user profile",
                "Expected status 200, received 500\n\n  at Object.<anonymous> (src/user-api.test.ts:45:12)",
            ),
            skipped("deletes a user"),
        ],
    },
    Suite {
        name: "db.test.ts",
        tests: &[
            passed("connects to the database"),
            failed(
                "times out a slow query",
                "Exceeded timeout of 5000 ms for a test.\n\n  at Object.<anonymous> (src/db.test.ts:22:3)",
            ),
        ],
    },
];

pub struct TestResultsSuites {
    run_open: bool,
    suites_open: [bool; 3],
    tests_open: HashSet<&'static str>,
}

impl TestResultsSuites {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            run_open: true,
            suites_open: [false, true, true],
            tests_open: HashSet::new(),
        }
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

impl Render for TestResultsSuites {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <Trace max_w={px(384.)}>{self.run_row(cx)}</Trace>
        }
    }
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
