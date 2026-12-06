---
title: Test Results
description: Displays a test run by the agent, with its suites and failures.
group: ai-elements
---

<ComponentPreview name="test_results_demo" compact />

Test Results is a test run by the agent. The summary line counts what passed and failed. Open it to see each suite, its tests, and the error for each failure.

Test Results is built with `Trace` with a `TraceCollapsible` for the run and for each suite.

## Usage

```rust
use rustcn::{
    CodeBlock, CodeBlockContent, CodeBlockSize, Icon, IconName, Trace, TraceCollapsible,
    TraceCollapsibleContent, TraceCollapsibleTrigger, TraceIcon, TraceLine, TraceStatus,
    TraceTitle,
};
```

```rust
markup! {
    <Trace>
        <TraceCollapsible
            open={self.open}
            on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                this.open = open;
                cx.notify();
            })}
        >
            <TraceCollapsibleTrigger>
                <TraceLine status={TraceStatus::Error}>
                    <TraceIcon>{Icon::new(IconName::FlaskConical)}</TraceIcon>
                    <TraceTitle>"Ran 2 tests, 1 failed"</TraceTitle>
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <Trace>
                    <TraceLine>
                        <TraceIcon>{Icon::new(IconName::Check)}</TraceIcon>
                        <TraceTitle>"creates a user"</TraceTitle>
                    </TraceLine>
                    <TraceCollapsible open={self.error_open} on_open_change={...}>
                        <TraceCollapsibleTrigger>
                            <TraceLine status={TraceStatus::Error}>
                                <TraceIcon>{Icon::new(IconName::X)}</TraceIcon>
                                <TraceTitle>"updates a user profile"</TraceTitle>
                            </TraceLine>
                        </TraceCollapsibleTrigger>
                        <TraceCollapsibleContent>
                            <CodeBlock size={CodeBlockSize::Small}>
                                <CodeBlockContent wrap=true max_h={px(256.)}>
                                    "Expected status 200, received 500"
                                </CodeBlockContent>
                            </CodeBlock>
                        </TraceCollapsibleContent>
                    </TraceCollapsible>
                </Trace>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    </Trace>
}
```

## Suites

Group tests by file. Each suite is a collapsible line with a `Trace` of its tests. Open the suites that have a failure: start their `open` at `true`.

<ComponentPreview name="test_results_suites" compact />

```rust
markup! {
    <TraceCollapsible open={self.suites_open[ix]} on_open_change={...}>
        <TraceCollapsibleTrigger>
            <TraceLine status={if failed > 0 { TraceStatus::Error } else { TraceStatus::Done }}>
                <TraceIcon>{Icon::new(IconName::FileCode)}</TraceIcon>
                <TraceTitle>"user-api.test.ts, 14 tests, 2 failed"</TraceTitle>
            </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent>
            <Trace>...</Trace>
        </TraceCollapsibleContent>
    </TraceCollapsible>
}
```

## API Reference

Test Results is built with `Trace` and `CodeBlock`. See the API reference of `Trace`.
