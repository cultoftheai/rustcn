use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Run the checks, then build the app.";

const COMMANDS: [(&str, &[&str]); 3] = [
    ("pnpm lint", &["> acme-chat@0.1.0 lint", "> eslint ."]),
    (
        "pnpm test",
        &[
            "> acme-chat@0.1.0 test",
            "> vitest run",
            "",
            " ✓ lib/ai.test.ts (6 tests) 41ms",
            " ✓ components/chat.test.tsx (9 tests) 212ms",
            "",
            " Test Files  2 passed (2)",
            "      Tests  15 passed (15)",
        ],
    ),
    (
        "pnpm build",
        &[
            "> acme-chat@0.1.0 build",
            "> next build",
            "",
            "   ▲ Next.js 16.3.0",
            "   Creating an optimized production build ...",
            " ✓ Compiled successfully in 4.2s",
            " ✓ Generating static pages (12/12)",
            "",
            "Route (app)                Size  First Load JS",
            "┌ ○ /                     1.9 kB       112 kB",
            "└ ƒ /api/chat              141 B       102 kB",
        ],
    ),
];

const ANSWER: &str = "Lint and tests pass, and the build compiled both routes.";

pub struct TerminalDemo {
    shown: Vec<usize>,
    running: Option<usize>,
    open: [Option<bool>; 3],
    answer: String,
    busy: bool,
    reply: Option<Task<()>>,
}

impl TerminalDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            shown: COMMANDS.iter().map(|(_, output)| output.len()).collect(),
            running: None,
            open: [Some(false), Some(false), Some(true)],
            answer: ANSWER.to_string(),
            busy: false,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.shown = Vec::new();
        self.open = [None; 3];
        self.answer = String::new();
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn command_row(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let (command, lines) = COMMANDS[ix];
        let running = self.running == Some(ix);
        let output = lines[..self.shown[ix]].join("\n");
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open[ix].unwrap_or(running && !output.is_empty())}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open[ix] = Some(open);
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("terminal", ix)}>
                    <TraceLine
                        id={("terminal-line", ix)}
                        status={if running { TraceStatus::Running } else { TraceStatus::Done }}
                    >
                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                        <TraceTitle>
                            {format!("{} {command}", if running { "Running" } else { "Ran" })}
                        </TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock size={CodeBlockSize::Small}>
                        <CodeBlockContent id={("terminal-output", ix)} wrap=true max_h={px(256.)}>
                            {output}
                        </CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for TerminalDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<AnyElement> = (0..self.shown.len())
            .map(|ix| self.command_row(ix, cx))
            .collect();
        let theme = cx.theme();
        markup! {
            <div>
                <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                    <Message align={MessageAlign::End}>
                        <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                            <BubbleContent>{QUESTION}</BubbleContent>
                        </Bubble>
                    </Message>
                    if !rows.is_empty() {
                        <Message>
                            <div flex flex_col gap_4 w_full>
                                <Trace>{..rows}</Trace>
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
            </div>
        }
    }
}

async fn play(this: WeakEntity<TerminalDemo>, cx: &mut AsyncApp) -> Option<()> {
    for (ix, (_, lines)) in COMMANDS.iter().enumerate() {
        update(&this, cx, |this| {
            this.shown.push(1);
            this.running = Some(ix);
        })?;
        for _ in 1..lines.len() {
            wait(cx, 200).await;
            update(&this, cx, |this| this.shown[ix] += 1)?;
        }
        wait(cx, 200).await;
        update(&this, cx, |this| this.running = None)?;
    }
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<TerminalDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut TerminalDemo),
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
