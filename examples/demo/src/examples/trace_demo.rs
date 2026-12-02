use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Why does pnpm install fail in CI?";

const REASONING: &str = "CI installs with a frozen lockfile, so the install stops when package.json and pnpm-lock.yaml disagree. I should check what the last commit changed, then reproduce the install.";

struct Tool {
    command: &'static str,
    duration: u64,
    output: &'static str,
    failed: bool,
}

const TOOLS: [Tool; 3] = [
    Tool {
        command: "pnpm --version",
        duration: 700,
        output: "10.18.0",
        failed: false,
    },
    Tool {
        command: "git diff --stat HEAD~1 -- package.json pnpm-lock.yaml",
        duration: 900,
        output: " package.json | 2 +-\n 1 file changed, 1 insertion(+), 1 deletion(-)",
        failed: false,
    },
    Tool {
        command: "pnpm install --frozen-lockfile",
        duration: 1200,
        output: "ERR_PNPM_OUTDATED_LOCKFILE  Cannot install with \"frozen-lockfile\" because pnpm-lock.yaml is not up to date with package.json",
        failed: true,
    },
];

const SOURCES: [(&str, &str); 2] = [
    (
        "pnpm install | pnpm.io",
        "https://pnpm.io/cli/install#--frozen-lockfile",
    ),
    (
        "Continuous Integration | pnpm.io",
        "https://pnpm.io/continuous-integration",
    ),
];

const ANSWER: &str = "The last commit bumped a version in package.json without updating pnpm-lock.yaml, so the frozen install fails. Run pnpm install locally and commit the lockfile.";

#[derive(Default)]
struct Reply {
    reasoning: String,
    thinking: bool,
    tools: Vec<bool>,
    sources: Option<bool>,
    text: String,
}

impl Reply {
    fn finished() -> Self {
        Self {
            reasoning: REASONING.to_string(),
            thinking: false,
            tools: vec![false; TOOLS.len()],
            sources: Some(false),
            text: ANSWER.to_string(),
        }
    }
}

pub struct TraceDemo {
    reply: Reply,
    busy: bool,
    thinking_open: Option<bool>,
    tools_open: [bool; 3],
    sources_open: bool,
    replay: Option<Task<()>>,
}

impl TraceDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            reply: Reply::finished(),
            busy: false,
            thinking_open: None,
            tools_open: [false, true, false],
            sources_open: false,
            replay: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.reply = Reply {
            thinking: true,
            ..Reply::default()
        };
        self.busy = true;
        self.thinking_open = None;
        self.tools_open = [false, true, false];
        self.sources_open = false;
        self.replay = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn thinking_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = self.reply.thinking;
        let line = markup! {
            <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                <TraceIcon>
                    if running {
                        <Spinner />
                    } else {
                        {Icon::new(IconName::CircleCheck)}
                    }
                </TraceIcon>
                <TraceTitle>{if running { "Thinking" } else { "Thought for 5s" }}</TraceTitle>
            </TraceLine>
        };
        if self.reply.reasoning.is_empty() {
            return line.into_any_element();
        }
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.thinking_open.unwrap_or(running)}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.thinking_open = Some(open);
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>{line}</TraceCollapsibleTrigger>
                <TraceCollapsibleContent>{self.reply.reasoning.clone()}</TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn tool_row(&self, ix: usize, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let tool = &TOOLS[ix];
        if running {
            return markup! {
                <TraceLine id={("tool-line", ix)} status={TraceStatus::Running}>
                    <TraceIcon><Spinner id={("tool-spinner", ix)} /></TraceIcon>
                    <TraceTitle>{format!("Running {}", tool.command)}</TraceTitle>
                </TraceLine>
            }
            .into_any_element();
        }
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.tools_open[ix]}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.tools_open[ix] = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("tool", ix)}>
                    <TraceLine status={if tool.failed { TraceStatus::Error } else { TraceStatus::Done }}>
                        <TraceIcon>
                            {Icon::new(if tool.failed { IconName::CircleAlert } else { IconName::CircleCheck })}
                        </TraceIcon>
                        <TraceTitle>
                            {format!("{} {}", if tool.failed { "Failed to run" } else { "Ran" }, tool.command)}
                        </TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock
                        size={CodeBlockSize::Small}
                        variant={if tool.failed { CodeBlockVariant::Destructive } else { CodeBlockVariant::Default }}
                    >
                        <CodeBlockContent wrap=true max_h={px(256.)}>{tool.output}</CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn sources_row(&self, running: bool, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.sources_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.sources_open = open;
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger>
                    <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                        <TraceIcon>
                            if running {
                                <Spinner />
                            } else {
                                {Icon::new(IconName::Globe)}
                            }
                        </TraceIcon>
                        <TraceTitle>
                            {format!("{} {} sources", if running { "Using" } else { "Used" }, SOURCES.len())}
                        </TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <Trace>
                        for (ix, &(title, url)) in SOURCES.iter().enumerate() {
                            <TraceLine id={("source", ix)} on_click={move |_, _, cx| cx.open_url(url)}>
                                <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                                <TraceTitle>{title}</TraceTitle>
                                <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
                            </TraceLine>
                        }
                    </Trace>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }
}

impl Render for TraceDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let thinking = self.thinking_row(cx);
        let tools: Vec<AnyElement> = self
            .reply
            .tools
            .iter()
            .enumerate()
            .map(|(ix, running)| self.tool_row(ix, *running, cx))
            .collect();
        let sources = self
            .reply
            .sources
            .map(|running| self.sources_row(running, cx));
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
                            {thinking}
                            {..tools}
                            if let Some(sources) = sources {
                                {sources}
                            }
                        </Trace>
                        if !self.reply.text.is_empty() {
                            <div>{self.reply.text.clone()}</div>
                        }
                    </div>
                </Message>
                if !self.busy {
                    <div flex mt_auto>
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

async fn play(this: WeakEntity<TraceDemo>, cx: &mut AsyncApp) -> Option<()> {
    for word in words(REASONING) {
        update(&this, cx, |reply| reply.reasoning.push_str(word))?;
        wait(cx, 40).await;
    }
    update(&this, cx, |reply| reply.thinking = false)?;
    for (ix, tool) in TOOLS.iter().enumerate() {
        update(&this, cx, |reply| reply.tools.push(true))?;
        wait(cx, tool.duration).await;
        update(&this, cx, |reply| reply.tools[ix] = false)?;
    }
    update(&this, cx, |reply| reply.sources = Some(true))?;
    wait(cx, 1000).await;
    update(&this, cx, |reply| reply.sources = Some(false))?;
    for word in words(ANSWER) {
        update(&this, cx, |reply| reply.text.push_str(word))?;
        wait(cx, 20).await;
    }
    this.update(cx, |this, cx| {
        this.busy = false;
        cx.notify();
    })
    .ok()
}

fn update(
    this: &WeakEntity<TraceDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut Reply),
) -> Option<()> {
    this.update(cx, |this, cx| {
        change(&mut this.reply);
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
