use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "How do I start an Astro project with pnpm?";

const ANSWER: &str = "Run pnpm create astro@latest and follow the prompts. It scaffolds the project and installs the dependencies.";

const SOURCES: [(&str, &str); 3] = [
    (
        "Install Astro | docs.astro.build",
        "https://docs.astro.build/en/install-and-setup/",
    ),
    (
        "create-astro | npmjs.com",
        "https://www.npmjs.com/package/create-astro",
    ),
    ("pnpm create | pnpm.io", "https://pnpm.io/cli/create"),
];

pub struct SourcesDemo {
    text: String,
    sources: usize,
    open: bool,
    busy: bool,
    reply: Option<Task<()>>,
}

impl SourcesDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            text: ANSWER.to_string(),
            sources: SOURCES.len(),
            open: true,
            busy: false,
            reply: None,
        }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        self.text = String::new();
        self.sources = 0;
        self.open = true;
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn sources_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let shown = &SOURCES[..self.sources];
        let view = cx.entity();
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
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                            <TraceTitle>{format!("Used {} sources", shown.len())}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>
                            for (ix, &(title, url)) in shown.iter().enumerate() {
                                <TraceLine id={("source", ix)} on_click={move |_, _, cx| cx.open_url(url)}>
                                    <TraceTitle>{title}</TraceTitle>
                                    <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
                                </TraceLine>
                            }
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
        .into_any_element()
    }
}

impl Render for SourcesDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sources = self.sources_row(cx);
        let theme = cx.theme();
        markup! {
            <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                <Message align={MessageAlign::End}>
                    <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                        <BubbleContent>{QUESTION}</BubbleContent>
                    </Bubble>
                </Message>
                if !self.text.is_empty() || self.sources > 0 {
                    <Message>
                        <div flex flex_col gap_4 w_full>
                            if !self.text.is_empty() {
                                <div>{self.text.clone()}</div>
                            }
                            if self.sources > 0 {
                                {sources}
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

async fn play(this: WeakEntity<SourcesDemo>, cx: &mut AsyncApp) -> Option<()> {
    for word in words(ANSWER) {
        update(&this, cx, |this| this.text.push_str(word))?;
        wait(cx, 20).await;
    }
    for _ in SOURCES {
        update(&this, cx, |this| this.sources += 1)?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<SourcesDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut SourcesDemo),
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
