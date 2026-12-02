use gpui::{Context, Div, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

const MESSAGES: [(&str, Role, &str); 4] = [
    (
        "open-1",
        Role::User,
        "This is the first message the user sent in the conversation.",
    ),
    (
        "open-2",
        Role::Assistant,
        "Workspace creation rose 8%, but first invite completion only rose 2%.",
    ),
    (
        "open-3",
        Role::User,
        "This is the last message the user sent in the conversation.",
    ),
    (
        "open-4",
        Role::Assistant,
        "Start with the invite step. Teams are creating workspaces but waiting to add collaborators.\n\nRecommended follow-up:\n\n1. Compare invite drop-off by account size.\n2. Check whether users who skip invites still return within 24 hours.\n3. Review the empty-state copy on the first project screen.\n4. Segment activation by template, since template users may not need invites right away.\n\nIf that pattern holds, the next experiment should make collaboration useful earlier instead of prompting for invites harder.",
    ),
];

const POSITIONS: [(&str, MessageScrollerPosition); 3] = [
    ("start", MessageScrollerPosition::Start),
    ("end", MessageScrollerPosition::End),
    ("last-anchor", MessageScrollerPosition::LastAnchor),
];

pub struct MessageScrollerOpeningPosition {
    position: SharedString,
    scroller: Entity<MessageScrollerState>,
}

impl MessageScrollerOpeningPosition {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            position: "last-anchor".into(),
            scroller: scroller(MessageScrollerPosition::LastAnchor, cx),
        }
    }

    fn select(&mut self, value: SharedString, cx: &mut Context<Self>) {
        let Some((_, position)) = POSITIONS.iter().find(|(name, _)| value == *name) else {
            return;
        };
        self.scroller = scroller(*position, cx);
        self.position = value;
        cx.notify();
    }
}

impl Render for MessageScrollerOpeningPosition {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let theme = cx.theme();
        let rows = MESSAGES.iter().map(|(id, role, text)| row(id, *role, text));
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <Card w_full h={px(560.)} gap_0>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Opening Position"</CardTitle>
                        <CardDescription>"Choose where a saved transcript opens."</CardDescription>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 overflow_hidden p_0>
                        <MessageScroller state={&self.scroller}>
                            <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
                            <MessageScrollerButton />
                        </MessageScroller>
                    </CardContent>
                    <CardFooter justify_center>
                        <Tabs
                            w_full
                            value={self.position.clone()}
                            on_change={move |value, _, cx| view.update(cx, |this, cx| this.select(value, cx))}
                        >
                            <TabsList w_full>
                                for (name, _) in POSITIONS {
                                    <TabsTrigger value={name}>{name}</TabsTrigger>
                                }
                            </TabsList>
                        </Tabs>
                    </CardFooter>
                </Card>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Toggle the defaultScrollPosition to see where the transcript starts when you open the thread"
                </div>
            </div>
        }
    }
}

fn scroller(
    position: MessageScrollerPosition,
    cx: &mut Context<MessageScrollerOpeningPosition>,
) -> Entity<MessageScrollerState> {
    cx.new(|_| MessageScrollerState::new().default_scroll_position(position))
}

fn row(id: &'static str, role: Role, text: &str) -> MessageScrollerItem {
    MessageScrollerItem::new()
        .message_id(id)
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
