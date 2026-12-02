use gpui::{Context, Div, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

const MESSAGES: [(&str, Role, &str); 8] = [
    (
        "command-activation",
        Role::User,
        "We're seeing activation dip after workspace creation. Can you help me find the likely step?",
    ),
    (
        "command-2",
        Role::Assistant,
        "The sharpest drop is between creating the workspace and inviting the first teammate.\n\nWorkspace creation is still healthy, but the invite step is where users pause. That suggests the product is asking for collaboration before the user has enough confidence in the workspace.",
    ),
    (
        "command-compare",
        Role::User,
        "What should I compare before we change the onboarding flow?",
    ),
    (
        "command-4",
        Role::Assistant,
        "Compare three cohorts:\n\n1. Users who choose a template before inviting teammates.\n2. Users who start from a blank workspace.\n3. Users who skip invites and return within 24 hours.\n\nIf template users invite faster, the fix is probably better first-run guidance rather than a louder invite prompt.",
    ),
    (
        "command-experiment",
        Role::User,
        "Can you turn that into an experiment?",
    ),
    (
        "command-6",
        Role::Assistant,
        "Yes. Create a variant that shows a short checklist after workspace creation:\n\n- Pick a template.\n- Add one project detail.\n- Invite a teammate when the workspace has context.\n\nMeasure first invite completion, 24-hour return rate, and whether teams create a second project.",
    ),
    (
        "command-risk",
        Role::User,
        "What's the risk if we delay the invite prompt?",
    ),
    (
        "command-8",
        Role::Assistant,
        "The main risk is reducing team creation for accounts that already know who they want to invite.\n\nTo protect that path, keep the invite action visible in the header and only change the primary empty-state guidance. That gives confident teams a direct route without forcing uncertain users through the invite step too early.",
    ),
];

pub struct MessageScrollerCommands {
    menu_open: bool,
    scroller: Entity<MessageScrollerState>,
}

impl MessageScrollerCommands {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            menu_open: false,
            scroller: cx.new(|_| {
                MessageScrollerState::new().default_scroll_position(MessageScrollerPosition::End)
            }),
        }
    }

    fn command_menu(&self, cx: &mut Context<Self>) -> DropdownMenu {
        let view = cx.entity();
        let items = MESSAGES
            .iter()
            .filter(|(_, role, _)| *role == Role::User)
            .map(|(id, _, text)| {
                let scroller = self.scroller.clone();
                DropdownMenuItem::new()
                    .id(*id)
                    .on_select(move |_, cx| {
                        scroller.update(cx, |scroller, cx| scroller.scroll_to_message(*id, cx));
                    })
                    .child(trimmed(text))
            });
        markup! {
            <DropdownMenu
                open={self.menu_open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.menu_open = open;
                    cx.notify();
                })}
                trigger=<Button variant={ButtonVariant::Secondary} expanded={self.menu_open}>"Jump to..."</Button>
            >
                <DropdownMenuContent align={DropdownMenuAlign::End} w={px(256.)}>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Conversations"</DropdownMenuLabel>
                        {..items}
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        }
    }
}

impl Render for MessageScrollerCommands {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let menu = self.command_menu(cx);
        let theme = cx.theme();
        let rows = MESSAGES.iter().map(|(id, role, text)| row(id, *role, text));
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <Card w_full h={px(560.)} gap_0>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Commands"</CardTitle>
                        <CardDescription>"Drive the transcript from outside."</CardDescription>
                        <CardAction>{menu}</CardAction>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 overflow_hidden p_0>
                        <MessageScroller state={&self.scroller}>
                            <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
                            <MessageScrollerButton />
                        </MessageScroller>
                    </CardContent>
                </Card>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Use the controls to jump to any message in the conversation."
                </div>
            </div>
        }
    }
}

fn trimmed(text: &str) -> String {
    if text.chars().count() > 42 {
        format!("{}...", text.chars().take(39).collect::<String>())
    } else {
        text.to_string()
    }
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
