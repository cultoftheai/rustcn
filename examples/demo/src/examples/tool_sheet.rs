use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Which AI SDK version does this app use?";

const PACKAGE_JSON: &str = r#"{
  "name": "acme-chat",
  "private": true,
  "dependencies": {
    "@ai-sdk/react": "^4.0.0",
    "ai": "^7.0.0",
    "next": "^16.3.0"
  }
}"#;

const ANSWER: &str = "It uses ai 7 with @ai-sdk/react 4.";

pub struct ToolSheet {
    sent: bool,
    reading: Option<bool>,
    answer: String,
    busy: bool,
    sheet_open: bool,
    reply: Option<Task<()>>,
}

impl ToolSheet {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            sent: false,
            reading: None,
            answer: String::new(),
            busy: false,
            sheet_open: false,
            reply: None,
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        self.sent = true;
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, cx).await;
        }));
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.sent = false;
        self.reading = None;
        self.answer = String::new();
        self.sheet_open = false;
        self.reply = None;
        cx.notify();
    }

    fn tool_line(&self, reading: bool, cx: &mut Context<Self>) -> AnyElement {
        if reading {
            return markup! {
                <Trace>
                    <TraceLine status={TraceStatus::Running}>
                        <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                        <TraceTitle>"Reading package.json"</TraceTitle>
                    </TraceLine>
                </Trace>
            }
            .into_any_element();
        }
        markup! {
            <Trace>
                <TraceLine
                    on_click={cx.listener(|this, _, _, cx| {
                        this.sheet_open = true;
                        cx.notify();
                    })}
                >
                    <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                    <TraceTitle>"Read package.json"</TraceTitle>
                    <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
                </TraceLine>
            </Trace>
        }
        .into_any_element()
    }
}

impl Render for ToolSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tool = self.reading.map(|reading| self.tool_line(reading, cx));
        let view = cx.entity();
        let theme = cx.theme();
        markup! {
            <div>
                <div flex flex_col w={px(384.)} min_h={px(288.)} gap_4 py_6 text_size={theme.text_sm}>
                    if self.sent {
                        <Message align={MessageAlign::End}>
                            <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                                <BubbleContent>{QUESTION}</BubbleContent>
                            </Bubble>
                        </Message>
                    }
                    if let Some(tool) = tool {
                        <Message>
                            <div flex flex_col gap_4 w_full>
                                {tool}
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
                    <Sheet
                        open={self.sheet_open}
                        title=<div font_family={theme.font_mono.clone()}>"package.json"</div>
                        description={format!("{} lines", PACKAGE_JSON.lines().count())}
                        on_close={move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.sheet_open = false;
                                cx.notify();
                            })
                        }}
                    >
                        <div px_6 pb_6>
                            <CodeBlock>
                                <CodeBlockContent line_numbers=true>{PACKAGE_JSON}</CodeBlockContent>
                            </CodeBlock>
                        </div>
                    </Sheet>
                </div>
            </div>
        }
    }
}

async fn play(this: WeakEntity<ToolSheet>, cx: &mut AsyncApp) -> Option<()> {
    update(&this, cx, |this| this.reading = Some(true))?;
    wait(cx, 900).await;
    update(&this, cx, |this| this.reading = Some(false))?;
    for word in words(ANSWER) {
        update(&this, cx, |this| this.answer.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<ToolSheet>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut ToolSheet),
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
