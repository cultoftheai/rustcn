use std::time::Duration;

use gpui::{
    AnyElement, AsyncApp, Context, IntoElement, Render, Task, WeakEntity, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const QUESTION: &str = "Clean up the build folder.";

const REASONING: &str = "The build output lives in dist. Deleting it cannot be undone, so I should ask before I run the command.";

const COMMAND: &str = "rm -rf dist";

const APPROVED_ANSWER: &str = "Removed the dist folder.";

const DENIED_ANSWER: &str = "Okay, I left the dist folder in place.";

#[derive(Clone, Copy, PartialEq)]
enum ToolState {
    Hidden,
    Requested,
    Running,
    Ran,
    Denied,
}

pub struct ToolApproval {
    sent: bool,
    reasoning: String,
    thinking: bool,
    reasoning_open: Option<bool>,
    tool: ToolState,
    text: String,
    busy: bool,
    reply: Option<Task<()>>,
}

impl ToolApproval {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            sent: false,
            reasoning: String::new(),
            thinking: false,
            reasoning_open: None,
            tool: ToolState::Hidden,
            text: String::new(),
            busy: false,
            reply: None,
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        self.sent = true;
        self.thinking = true;
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            ask(this, cx).await;
        }));
        cx.notify();
    }

    fn answer(&mut self, approved: bool, cx: &mut Context<Self>) {
        self.tool = if approved {
            ToolState::Running
        } else {
            ToolState::Denied
        };
        self.busy = true;
        self.reply = Some(cx.spawn(async move |this, cx| {
            respond(this, approved, cx).await;
        }));
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        *self = Self {
            sent: false,
            reasoning: String::new(),
            thinking: false,
            reasoning_open: None,
            tool: ToolState::Hidden,
            text: String::new(),
            busy: false,
            reply: None,
        };
        cx.notify();
    }

    fn reasoning_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let running = self.thinking;
        let icon = if running {
            Spinner::new().into_any_element()
        } else {
            Icon::new(IconName::CircleCheck).into_any_element()
        };
        let view = cx.entity();
        markup! {
            <Trace>
                <TraceCollapsible
                    open={self.reasoning_open.unwrap_or(running)}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.reasoning_open = Some(open);
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status={if running { TraceStatus::Running } else { TraceStatus::Done }}>
                            <TraceIcon>{icon}</TraceIcon>
                            <TraceTitle>{if running { "Thinking" } else { "Thought" }}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>{self.reasoning.clone()}</TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        }
        .into_any_element()
    }

    fn approval_item(&self, cx: &mut Context<Self>) -> AnyElement {
        markup! {
            <Item variant={ItemVariant::Outline} size={ItemSize::Small}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Terminal)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>{format!("Run {COMMAND}?")}</ItemTitle>
                    <ItemDescription>"The command runs in this project."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button
                        size={ButtonSize::Small}
                        variant={ButtonVariant::Outline}
                        on_click={cx.listener(|this, _, _, cx| this.answer(false, cx))}
                    >
                        "Deny"
                    </Button>
                    <Button
                        size={ButtonSize::Small}
                        on_click={cx.listener(|this, _, _, cx| this.answer(true, cx))}
                    >
                        "Approve"
                    </Button>
                </ItemActions>
            </Item>
        }
        .into_any_element()
    }

    fn tool_line(&self) -> AnyElement {
        let (status, verb) = match self.tool {
            ToolState::Running => (TraceStatus::Running, "Running"),
            ToolState::Ran => (TraceStatus::Done, "Ran"),
            _ => (TraceStatus::Done, "Denied"),
        };
        markup! {
            <Trace>
                <TraceLine status={status}>
                    <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                    <TraceTitle>{format!("{verb} {COMMAND}")}</TraceTitle>
                </TraceLine>
            </Trace>
        }
        .into_any_element()
    }

    fn tool_part(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match self.tool {
            ToolState::Hidden => None,
            ToolState::Requested => Some(self.approval_item(cx)),
            _ => Some(self.tool_line()),
        }
    }
}

impl Render for ToolApproval {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reasoning = (!self.reasoning.is_empty()).then(|| self.reasoning_row(cx));
        let tool = self.tool_part(cx);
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
                    if let Some(reasoning) = reasoning {
                        <Message>
                            <div flex flex_col gap_4 w_full>
                                {reasoning}
                                if let Some(tool) = tool {
                                    {tool}
                                }
                                if !self.text.is_empty() {
                                    <div>{self.text.clone()}</div>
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
                </div>
            </div>
        }
    }
}

async fn ask(this: WeakEntity<ToolApproval>, cx: &mut AsyncApp) -> Option<()> {
    wait(cx, 600).await;
    for word in words(REASONING) {
        update(&this, cx, |this| this.reasoning.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.thinking = false)?;
    wait(cx, 400).await;
    update(&this, cx, |this| {
        this.tool = ToolState::Requested;
        this.busy = false;
    })
}

async fn respond(this: WeakEntity<ToolApproval>, approved: bool, cx: &mut AsyncApp) -> Option<()> {
    wait(cx, 600).await;
    if approved {
        update(&this, cx, |this| this.tool = ToolState::Ran)?;
    }
    let text = if approved {
        APPROVED_ANSWER
    } else {
        DENIED_ANSWER
    };
    for word in words(text) {
        update(&this, cx, |this| this.text.push_str(word))?;
        wait(cx, 20).await;
    }
    update(&this, cx, |this| this.busy = false)
}

fn update(
    this: &WeakEntity<ToolApproval>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut ToolApproval),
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
