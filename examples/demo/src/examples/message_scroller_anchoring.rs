use gpui::{Context, Div, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

const SCRIPT: [(&str, Role, &str); 6] = [
    (
        "anchor-1-user",
        Role::User,
        "Can you show me how anchoring behaves when a new prompt starts the turn?",
    ),
    (
        "anchor-1-assistant",
        Role::Assistant,
        "Append the user prompt first, then append the assistant response. With User selected, the prompt settles near the top and the assistant response fills in below it.",
    ),
    (
        "anchor-2-user",
        Role::User,
        "What changes when assistant messages are the anchor?",
    ),
    (
        "anchor-2-assistant",
        Role::Assistant,
        "Now each assistant response is the item `MessageScroller` keeps in view. This is useful when the reply is the moment you want readers to land on after each turn.",
    ),
    (
        "anchor-3-user",
        Role::User,
        "Can I switch roles and keep adding turns?",
    ),
    (
        "anchor-3-assistant",
        Role::Assistant,
        "Yes. The next appended message with the selected role becomes the anchor, so you can compare user and assistant anchoring without resetting the demo.",
    ),
];

pub struct MessageScrollerAnchoring {
    anchor: SharedString,
    count: usize,
    scroller: Entity<MessageScrollerState>,
}

impl MessageScrollerAnchoring {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            anchor: "user".into(),
            count: 0,
            scroller: cx.new(|_| MessageScrollerState::new()),
        }
    }

    fn anchor_role(&self) -> Role {
        if self.anchor == "assistant" {
            Role::Assistant
        } else {
            Role::User
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        self.count = (self.count + 1).min(SCRIPT.len());
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.count = 0;
        self.scroller = cx.new(|_| MessageScrollerState::new());
        cx.notify();
    }

    fn select_anchor(&mut self, value: Vec<SharedString>, cx: &mut Context<Self>) {
        if let Some(anchor) = value.into_iter().next() {
            self.anchor = anchor;
            self.reset(cx);
        }
    }

    fn transcript(&self) -> MessageScroller {
        let anchor = self.anchor_role();
        let rows = SCRIPT[..self.count]
            .iter()
            .map(|(id, role, text)| row(id, *role, text, *role == anchor));
        markup! {
            <MessageScroller state={&self.scroller}>
                <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
                <MessageScrollerButton />
            </MessageScroller>
        }
    }
}

impl Render for MessageScrollerAnchoring {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reset = cx.entity();
        let toggle = cx.entity();
        let send = cx.entity();
        let theme = cx.theme();
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <Card w_full h={px(560.)} gap_0>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Anchoring Turns"</CardTitle>
                        <CardDescription>"Choose which role settles near the top edge."</CardDescription>
                        <CardAction>
                            <Button
                                variant={ButtonVariant::Outline}
                                size={ButtonSize::Icon}
                                disabled={self.count == 0}
                                on_click={move |_, _, cx| reset.update(cx, |this, cx| this.reset(cx))}
                            >
                                {Icon::new(IconName::RotateCw)}
                            </Button>
                        </CardAction>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 overflow_hidden p_0>
                        if self.count == 0 {
                            <Empty h_full>
                                <EmptyHeader>
                                    <EmptyMedia variant={EmptyMediaVariant::Icon}>
                                        {Icon::new(IconName::MessageCircleDashed)}
                                    </EmptyMedia>
                                    <EmptyTitle>"No anchored messages yet"</EmptyTitle>
                                    <EmptyDescription>
                                        "Send the first message to see the selected role anchor."
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        } else {
                            {self.transcript()}
                        }
                    </CardContent>
                    <CardFooter>
                        <ToggleGroup
                            value={[self.anchor.clone()]}
                            on_change={move |value, _, cx| toggle.update(cx, |this, cx| this.select_anchor(value, cx))}
                        >
                            <ToggleGroupItem value="user">"User"</ToggleGroupItem>
                            <ToggleGroupItem value="assistant">"Assistant"</ToggleGroupItem>
                        </ToggleGroup>
                        <Button
                            size={ButtonSize::Icon}
                            ml_auto
                            disabled={self.count == SCRIPT.len()}
                            on_click={move |_, _, cx| send.update(cx, |this, cx| this.send(cx))}
                        >
                            {Icon::new(IconName::ArrowUp)}
                        </Button>
                    </CardFooter>
                </Card>
                <div mx_auto max_w={px(320.)} px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Toggle the anchor role, then send messages to compare where turns settle."
                </div>
            </div>
        }
    }
}

fn row(id: &'static str, role: Role, text: &str, anchor: bool) -> MessageScrollerItem {
    MessageScrollerItem::new()
        .message_id(id)
        .scroll_anchor(anchor)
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
