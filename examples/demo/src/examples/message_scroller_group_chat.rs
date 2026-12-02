use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Turn {
    Idle,
    Marker,
    Message,
}

pub struct MessageScrollerGroupChat {
    demo_key: usize,
    turn: Turn,
}

impl MessageScrollerGroupChat {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            demo_key: 0,
            turn: Turn::Idle,
        }
    }

    fn advance(&mut self, cx: &mut Context<Self>) {
        self.turn = match self.turn {
            Turn::Idle => Turn::Marker,
            _ => Turn::Message,
        };
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.turn = Turn::Idle;
        self.demo_key += 1;
        cx.notify();
    }

    fn items(&self) -> Vec<MessageScrollerItem> {
        let mut items = vec![
            message(
                "group-1",
                "Grace",
                false,
                "@mary, the astrophage line keeps matching Venus energy output. Can you check my math?",
            ),
            message(
                "group-2",
                "Mary (Agent)",
                false,
                "Yes. Confirmed. The curve points to a microorganism harvesting stellar energy and breeding near carbon dioxide. If @rocky agrees, this is the clue we need.",
            ),
            message("group-3", "Grace", true, "ping @rocky"),
        ];
        if self.turn != Turn::Idle {
            items.push(marker("Rocky has joined the chat"));
        }
        if self.turn == Turn::Message {
            items.push(message(
                "group-5",
                "Rocky",
                false,
                "Amaze. Astrophage eats light, makes heat, goes to carbon dioxide. Rocky has fuel model. Grace is smart.",
            ));
        }
        items
    }
}

impl Render for MessageScrollerGroupChat {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reset = cx.entity();
        let advance = cx.entity();
        let theme = cx.theme();
        let items = self.items();
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <Card w_full h={px(560.)} gap_0>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Group Chat"</CardTitle>
                        <CardDescription>
                            "A group chat with several participants and an assistant. The Marker is marked as a turn."
                        </CardDescription>
                        <CardAction>
                            <Tooltip
                                trigger=<Button
                                    variant={ButtonVariant::Outline}
                                    size={ButtonSize::Icon}
                                    disabled={self.turn == Turn::Idle}
                                    on_click={move |_, _, cx| reset.update(cx, |this, cx| this.reset(cx))}
                                >
                                    {Icon::new(IconName::RotateCw)}
                                </Button>
                            >
                                "Reset"
                            </Tooltip>
                        </CardAction>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 p_0>
                        <MessageScroller id={("group-chat", self.demo_key)}>
                            <MessageScrollerContent p_4>{..items}</MessageScrollerContent>
                            <MessageScrollerButton />
                        </MessageScroller>
                    </CardContent>
                    <CardFooter flex_col items_center gap_2>
                        <Button
                            variant={ButtonVariant::Secondary}
                            w_full
                            disabled={self.turn == Turn::Message}
                            on_click={move |_, _, cx| advance.update(cx, |this, cx| this.advance(cx))}
                        >
                            if self.turn == Turn::Idle {
                                "Add Rocky"
                            } else {
                                "Send Message as Rocky"
                            }
                        </Button>
                        <div text_xs text_color={theme.muted_foreground}>
                            if self.turn == Turn::Idle {
                                "This will create a marker and make it the anchor"
                            } else {
                                "Now send Rocky's reply into the conversation"
                            }
                        </div>
                    </CardFooter>
                </Card>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "When a user joins, a marker is created. scrollAnchor on the marker marks it as the next turn"
                </div>
            </div>
        }
    }
}

fn message(
    id: &'static str,
    sender: &'static str,
    anchor: bool,
    text: &'static str,
) -> MessageScrollerItem {
    let current_user = sender == "Grace";
    let variant = match sender {
        "Grace" => BubbleVariant::Muted,
        "Mary (Agent)" => BubbleVariant::Ghost,
        _ => BubbleVariant::Tinted,
    };
    let align = if current_user {
        BubbleAlign::End
    } else {
        BubbleAlign::Start
    };
    let bubble = Bubble::new()
        .variant(variant)
        .align(align)
        .child(BubbleContent::new().child(text));
    let message = Message::new().child(bubble);
    let message = if current_user {
        message.align(MessageAlign::End)
    } else {
        message.header(sender)
    };
    MessageScrollerItem::new()
        .message_id(id)
        .scroll_anchor(anchor)
        .child(message)
}

fn marker(text: &'static str) -> MessageScrollerItem {
    MessageScrollerItem::new()
        .scroll_anchor(true)
        .child(Marker::new().variant(MarkerVariant::Separator).child(text))
}
