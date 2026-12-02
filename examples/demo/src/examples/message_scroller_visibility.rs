use std::time::Duration;

use gpui::{Context, Div, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

const MESSAGES: [(&str, Role, &str); 8] = [
    (
        "vis-brief",
        Role::User,
        "Review the incident handoff and tell me what to read first.",
    ),
    (
        "visibility-2",
        Role::Assistant,
        "Start with the summary and the impact section. The regression affected the upload queue, but the recovery path completed for every queued job.",
    ),
    ("vis-impact", Role::User, "What was the customer impact?"),
    (
        "visibility-4",
        Role::Assistant,
        "Impact was limited to delayed processing.\n\nNo records were dropped, and the reconciliation worker confirmed each retry batch. Support saw confusion from two customers, but there were no checkout or billing errors.",
    ),
    ("vis-actions", Role::User, "What actions are open?"),
    (
        "visibility-6",
        Role::Assistant,
        "Keep the retry window enabled until the next deploy, then add a queue-depth alert as the long-term fix.\n\nThe alert should fire on sustained queue growth, not a single short spike.",
    ),
    (
        "vis-checklist",
        Role::User,
        "Give me the follow-up checklist.",
    ),
    (
        "visibility-8",
        Role::Assistant,
        "After that, compare the queue recovery graph with the deploy timeline so the handoff shows exactly when processing returned to baseline. That makes it easier for support and engineering to answer the same customer questions without re-reading the whole incident thread.\n\nI would also add a short owner note beside each follow-up item. The checklist is small, but ownership keeps the retry-window decision, alert tuning, and support macro from drifting into separate follow-up conversations.\n\nKeep the retry window enabled until the next deploy, then add a queue-depth alert as the long-term fix.\n\nThe alert should fire on sustained queue growth, not a single short spike.",
    ),
];

pub struct MessageScrollerVisibility {
    scroller: Entity<MessageScrollerState>,
}

impl MessageScrollerVisibility {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            scroller: cx.new(|_| MessageScrollerState::new().scroll_margin(px(12.))),
        }
    }

    fn outline(&self, cx: &Context<Self>) -> HoverCard {
        let theme = cx.theme();
        let current = self.scroller.read(cx).current_anchor_id();
        let is_current = |id: &str| current.as_ref().is_some_and(|current| current == id);
        let user_messages = || MESSAGES.iter().filter(|(_, role, _)| *role == Role::User);
        let bars = user_messages().map(|(id, _, _)| {
            let color = if is_current(id) {
                theme.foreground
            } else {
                theme.muted_foreground.opacity(0.4)
            };
            div().h(px(2.)).w(px(16.)).rounded_full().bg(color)
        });
        let items = user_messages().map(|(id, _, text)| {
            let scroller = self.scroller.clone();
            let accent = (theme.accent, theme.accent_foreground);
            div()
                .id(SharedString::from(*id))
                .flex()
                .min_h(px(28.))
                .items_center()
                .rounded(theme.radius_xl)
                .px_2()
                .py_1p5()
                .text_size(theme.text_sm)
                .cursor_pointer()
                .when(is_current(id), |item| {
                    item.bg(accent.0).text_color(accent.1)
                })
                .hover(move |style| style.bg(accent.0).text_color(accent.1))
                .on_click(move |_, _, cx| {
                    scroller.update(cx, |scroller, cx| scroller.scroll_to_message(*id, cx));
                })
                .child(trimmed(text))
        });
        markup! {
            <HoverCard
                delay={Duration::from_millis(10)}
                close_delay={Duration::from_millis(100)}
                side={HoverCardSide::Left}
                side_offset={px(-28.)}
                w={px(256.)}
                flex
                flex_col
                gap_1
                rounded={theme.radius_2xl}
                p_1
                trigger=<div
                    id="transcript-outline"
                    size={px(36.)}
                    flex
                    flex_col
                    items_center
                    justify_center
                    gap_1
                    rounded={theme.radius_md}
                >
                    {..bars}
                </div>
            >
                {..items}
            </HoverCard>
        }
    }
}

impl Render for MessageScrollerVisibility {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let outline = self.outline(cx);
        let theme = cx.theme();
        let rows = MESSAGES.iter().map(|(id, role, text)| row(id, *role, text));
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <div relative w_full>
                    <Card w_full h={px(560.)} gap_0>
                        <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                            <CardTitle>"Transcript Outline"</CardTitle>
                            <CardDescription>"Track the current anchored turn."</CardDescription>
                        </CardHeader>
                        <CardContent flex_1 min_h_0 overflow_hidden p_0>
                            <MessageScroller state={&self.scroller}>
                                <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
                                <MessageScrollerButton />
                            </MessageScroller>
                        </CardContent>
                    </Card>
                    <div absolute top_0 bottom_0 right={px(-48.)} flex items_center>
                        {outline}
                    </div>
                </div>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Open the outline to jump between anchored turns as you read."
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
