use gpui::{Context, Div, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

pub struct MessageScrollerScrollableExample {
    scroller: Entity<MessageScrollerState>,
}

impl MessageScrollerScrollableExample {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            scroller: cx.new(|_| {
                MessageScrollerState::new().default_scroll_position(MessageScrollerPosition::Start)
            }),
        }
    }
}

impl Render for MessageScrollerScrollableExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = scroll_status(self.scroller.read(cx).scrollable());
        let theme = cx.theme();
        let rows = (0..12).map(row);
        markup! {
            <div flex flex_col w_full max_w={px(384.)} gap_4>
                <Card w_full h={px(560.)} gap_0 overflow_hidden>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Scroll Status"</CardTitle>
                        <CardDescription>
                            "Where the reader can go scroll to based on current scroll position."
                        </CardDescription>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 overflow_hidden p_0>
                        <MessageScroller state={&self.scroller}>
                            <MessageScrollerContent gap_4 p_4>{..rows}</MessageScrollerContent>
                            <MessageScrollerButton />
                        </MessageScroller>
                    </CardContent>
                    <CardFooter
                        justify_center
                        text_center
                        text_size={theme.text_sm}
                        text_color={theme.muted_foreground}
                    >
                        {status}
                    </CardFooter>
                </Card>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Scroll the transcript to see the footer update."
                </div>
            </div>
        }
    }
}

fn scroll_status(scrollable: MessageScrollerScrollable) -> &'static str {
    match (scrollable.start, scrollable.end) {
        (true, true) => "You can scroll both ways.",
        (false, true) => "You are at the top. You can only scroll down.",
        (true, false) => "You are at the bottom. You can only scroll up.",
        (false, false) => "All messages fit in the viewport.",
    }
}

fn row(index: usize) -> MessageScrollerItem {
    let number = index + 1;
    let (role, text) = if index.is_multiple_of(2) {
        (Role::User, format!("Review scroll checkpoint {number}."))
    } else {
        (
            Role::Assistant,
            format!(
                "Checkpoint {number} is synced. The scrollable hook updates as the viewport moves.\n\nWhen the reader is at the first message, the footer should only point them down. Once they move into the middle of the transcript, it should explain that both directions are available.\n\nAt the latest message, the footer should switch again and only point them back up."
            ),
        )
    };
    MessageScrollerItem::new()
        .message_id(format!("scrollable-{number}"))
        .scroll_anchor(role == Role::User)
        .child(Message::new().align(align(role)).child(bubble(role, &text)))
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
