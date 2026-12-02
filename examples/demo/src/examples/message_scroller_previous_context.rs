use std::time::Duration;

use gpui::{
    Context, Div, Entity, IntoElement, Render, Task, Window, div, prelude::*, px, transparent_black,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

const DEFAULT_PEEK: f32 = 64.;

const SCRIPT: [(Role, &str); 8] = [
    (
        Role::User,
        "I'm building a chat for our app and the scroll behavior is driving me nuts. Every time the AI streams a reply, the whole thread jumps around.",
    ),
    (
        Role::Assistant,
        "That's the classic streaming scroll problem. Wrap your message list in `MessageScroller` and turn on `autoScroll` — the viewport pins to the bottom as tokens arrive, so users always see the latest text land in place.\n\nThe important part: it only auto-scrolls while the reader is already at the bottom. The moment they scroll up to read something earlier, auto-scroll backs off and their position is preserved. You get smooth streaming without fighting the user's intent.",
    ),
    (
        Role::User,
        "Okay, but when someone sends a new message the view still feels jarring — like the whole conversation reloads from the top.",
    ),
    (
        Role::Assistant,
        "MessageScrollerItem fixes that with turn anchoring. Set `scrollAnchor` on the turn that should settle near the top instead of blindly snapping to the document bottom.\n\nIt also leaves a small peek of the previous exchange visible above the anchor, so context isn't lost. The reply starts in view without that disorienting jump you get from a plain overflow container.",
    ),
    (
        Role::User,
        "And if they've scrolled up to re-read an older answer? I don't want to yank them back down.",
    ),
    (
        Role::Assistant,
        "You won't. Auto-scroll only runs when the viewport is already pinned to the bottom, so scrolling up is a deliberate opt-out — their place in the thread stays put even as new tokens keep arriving below.\n\nWhen there is content they haven't seen yet, `MessageScrollerButton` appears at the bottom of the viewport. One tap jumps them back to the newest message and re-engages auto-scroll. Same pattern as Slack or iMessage: quiet when you're caught up, helpful when you're not.",
    ),
    (Role::User, "Last one — does this work with assistive tech?"),
    (
        Role::Assistant,
        "`MessageScrollerContent` sets `role=\"log\"` and `aria-relevant=\"additions\"` by default, so screen readers announce new messages as they stream in.\n\nThe scroll button is a real `<button>` with an sr-only label, and it's removed from the tab order when you're already at the bottom — no ghost focus stops.",
    ),
];

pub struct MessageScrollerPreviousContext {
    messages: Vec<(Role, String)>,
    scroller: Entity<MessageScrollerState>,
    peek: f32,
    menu_open: bool,
    busy: bool,
    reply: Option<Task<()>>,
}

impl MessageScrollerPreviousContext {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            messages: initial_messages(),
            scroller: cx.new(|_| {
                MessageScrollerState::new()
                    .scroll_margin(px(24.))
                    .scroll_previous_item_peek(px(DEFAULT_PEEK))
            }),
            peek: DEFAULT_PEEK,
            menu_open: false,
            busy: false,
            reply: None,
        }
    }

    fn next_message(&self) -> Option<&'static str> {
        match SCRIPT.get(self.messages.len()) {
            Some((Role::User, text)) => Some(text),
            _ => None,
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let Some(text) = self.next_message() else {
            return;
        };
        self.messages.push((Role::User, text.to_string()));
        self.busy = true;
        let index = self.messages.len();
        let reply = SCRIPT.get(index).map_or("", |(_, text)| *text);
        self.reply = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1000))
                .await;
            for word in words(reply) {
                let shown = this.update(cx, |this, cx| {
                    match this.messages.get_mut(index) {
                        Some((_, text)) => text.push_str(word),
                        None => this.messages.push((Role::Assistant, word.to_string())),
                    }
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(35))
                    .await;
            }
            this.update(cx, |this, cx| {
                this.busy = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.messages = initial_messages();
        self.busy = false;
        self.reply = None;
        self.peek = DEFAULT_PEEK;
        self.scroller = cx.new(|_| {
            MessageScrollerState::new()
                .scroll_margin(px(24.))
                .scroll_previous_item_peek(px(DEFAULT_PEEK))
        });
        cx.notify();
    }

    fn set_peek(&mut self, value: Vec<f32>, cx: &mut Context<Self>) {
        self.peek = value.first().copied().unwrap_or(DEFAULT_PEEK);
        let peek = px(self.peek);
        self.scroller.update(cx, |scroller, cx| {
            scroller.set_scroll_previous_item_peek(peek, cx)
        });
        cx.notify();
    }

    fn transcript(&self) -> MessageScroller {
        let rows = self
            .messages
            .iter()
            .enumerate()
            .map(|(index, (role, text))| row(index, *role, text));
        markup! {
            <MessageScroller state={&self.scroller}>
                <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
                <MessageScrollerButton />
            </MessageScroller>
        }
    }

    fn input_group(&self, cx: &mut Context<Self>) -> Div {
        let menu = cx.entity();
        let send = cx.entity();
        let peek = cx.entity();
        let theme = cx.theme();
        let next = self.next_message();
        let background = if theme.mode() == ThemeMode::Dark {
            theme.input.opacity(0.3)
        } else {
            transparent_black()
        };
        markup! {
            <div
                w_full
                flex
                flex_col
                rounded={theme.radius_lg}
                border_1
                border_color={theme.input}
                bg={background}
            >
                <div h={px(56.)} w_full px_3 py_2p5 text_size={theme.text_sm}>
                    <div w_full line_clamp=2 text_ellipsis opacity={if self.busy { 0.6 } else { 1. }}>
                        if let Some(text) = next {
                            {text}
                        } else {
                            <div text_color={theme.muted_foreground}>"No messages queued. Reset the context."</div>
                        }
                    </div>
                </div>
                <div flex items_center gap_2 px_2p5 pb_2 pt_1>
                    <DropdownMenu
                        open={self.menu_open}
                        on_open_change={move |open, _, cx| menu.update(cx, |this, cx| {
                            this.menu_open = open;
                            cx.notify();
                        })}
                        trigger=<Button
                            variant={ButtonVariant::Outline}
                            size={ButtonSize::Icon}
                            expanded={self.menu_open}
                        >
                            {Icon::new(IconName::Plus)}
                        </Button>
                    >
                        <DropdownMenuContent
                            side={DropdownMenuSide::Top}
                            align={DropdownMenuAlign::Start}
                            w={px(176.)}
                        >
                            <DropdownMenuItem>{Icon::new(IconName::Paperclip)} "Add Photos & Files"</DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>{Icon::new(IconName::Image)} "Create Image"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Telescope)} "Deep Research"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Globe)} "Web Search"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <div flex w={px(112.)} items_center gap_2>
                        <div text_xs text_color={theme.muted_foreground}>{format!("{}px", self.peek)}</div>
                        <Slider
                            value={[self.peek]}
                            min={64.}
                            max={128.}
                            step={1.}
                            disabled={self.busy}
                            on_change={move |value, _, cx| peek.update(cx, |this, cx| this.set_peek(value, cx))}
                        />
                    </div>
                    <Button
                        size={ButtonSize::Icon}
                        ml_auto
                        disabled={next.is_none() || self.busy}
                        on_click={move |_, _, cx| send.update(cx, |this, cx| this.send(cx))}
                    >
                        {Icon::new(IconName::ArrowUp)}
                    </Button>
                </div>
            </div>
        }
    }
}

impl Render for MessageScrollerPreviousContext {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let input_group = self.input_group(cx);
        let theme = cx.theme();
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <Card w_full h={px(560.)} gap_0>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Keeping Context Visible"</CardTitle>
                        <CardDescription>"New turns keep part of the previous reply in view."</CardDescription>
                        <CardAction>
                            <Tooltip
                                trigger=<Button
                                    variant={ButtonVariant::Outline}
                                    size={ButtonSize::Icon}
                                    disabled={self.busy}
                                    on_click={move |_, _, cx| view.update(cx, |this, cx| this.reset(cx))}
                                >
                                    {Icon::new(IconName::RotateCw)}
                                </Button>
                            >
                                "Reset"
                            </Tooltip>
                        </CardAction>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 overflow_hidden p_0>
                        {self.transcript()}
                    </CardContent>
                    <CardFooter flex_col gap_2>{input_group}</CardFooter>
                </Card>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Adjust the slider and send. Observe the previous message peak"
                </div>
            </div>
        }
    }
}

fn initial_messages() -> Vec<(Role, String)> {
    SCRIPT[..2]
        .iter()
        .map(|(role, text)| (*role, text.to_string()))
        .collect()
}

fn row(index: usize, role: Role, text: &str) -> MessageScrollerItem {
    MessageScrollerItem::new()
        .message_id(format!("previous-context-{index}"))
        .scroll_anchor(role == Role::User)
        .child(Message::new().align(align(role)).child(bubble(role, text)))
}

fn bubble(role: Role, text: &str) -> Bubble {
    let content = BubbleContent::new()
        .flex()
        .flex_col()
        .gap_2()
        .children(paragraphs(text));
    match role {
        Role::User => Bubble::new()
            .variant(BubbleVariant::Muted)
            .align(BubbleAlign::End)
            .child(content),
        Role::Assistant => Bubble::new().variant(BubbleVariant::Ghost).child(content),
    }
}

fn paragraphs(text: &str) -> Vec<Div> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .map(|paragraph| div().child(paragraph.to_string()))
        .collect()
}

fn align(role: Role) -> MessageAlign {
    match role {
        Role::User => MessageAlign::End,
        Role::Assistant => MessageAlign::Start,
    }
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
