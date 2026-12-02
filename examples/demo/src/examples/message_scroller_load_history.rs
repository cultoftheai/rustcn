use gpui::{Context, Div, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    User,
    Assistant,
}

const HISTORY: [(Role, &str); 10] = [
    (Role::User, "Can you summarize the incident channel?"),
    (
        Role::Assistant,
        "The first alert was a delayed export job. It started backing up around 09:42 UTC and triggered the warning once the retry queue crossed the threshold.\n\nNo customer-facing checkout paths were affected, but exports for larger workspaces were running about 12 minutes behind.",
    ),
    (Role::User, "Was checkout affected?"),
    (
        Role::Assistant,
        "No checkout errors were reported. Payment authorization, order creation, and confirmation emails stayed inside their normal latency bands.\n\nThe only elevated metric was export queue depth, which maps to analytics downloads instead of checkout.",
    ),
    (Role::User, "What changed in the last deploy?"),
    (
        Role::Assistant,
        "Only the export queue worker changed. The deploy moved large CSV jobs onto the shared retry policy, which made each failed attempt hold a worker slot longer than before.\n\nThe app deploy did not include checkout, pricing, or billing API changes.",
    ),
    (Role::User, "Do we need to roll back?"),
    (
        Role::Assistant,
        "Not yet. Queue depth is recovering after we reduced retry concurrency, and the oldest pending job is now under five minutes old.\n\nKeep rollback ready if the queue starts climbing again, but the current trend points toward recovery.",
    ),
    (Role::User, "Keep watching for customer-visible issues."),
    (
        Role::Assistant,
        "I will watch the queue and support tags for another 15 minutes. I am tracking export failures, delayed download requests, and any support thread that mentions missing reports.\n\nIf those stay quiet through the next batch window, we can close this as an internal degradation.",
    ),
];

const INITIAL_VISIBLE_COUNT: usize = 5;

pub struct MessageScrollerLoadHistory {
    visible_count: usize,
    scroller: Entity<MessageScrollerState>,
}

impl MessageScrollerLoadHistory {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            visible_count: INITIAL_VISIBLE_COUNT,
            scroller: cx.new(|_| MessageScrollerState::new()),
        }
    }

    fn load_history(&mut self, cx: &mut Context<Self>) {
        self.visible_count = HISTORY.len();
        Toaster::add(
            Toast::new()
                .title("History loaded")
                .description("Scroll up to see earlier messages."),
            cx,
        );
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.visible_count = INITIAL_VISIBLE_COUNT;
        self.scroller = cx.new(|_| MessageScrollerState::new());
        cx.notify();
    }

    fn rows(&self) -> Vec<MessageScrollerItem> {
        let first = HISTORY.len() - self.visible_count;
        HISTORY
            .iter()
            .enumerate()
            .skip(first)
            .map(|(index, (role, text))| row(index, *role, text))
            .chain([MessageScrollerItem::new().child(
                Marker::new()
                    .variant(MarkerVariant::Separator)
                    .child("End of Conversation"),
            )])
            .collect()
    }
}

impl Render for MessageScrollerLoadHistory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reset = cx.entity();
        let load = cx.entity();
        let theme = cx.theme();
        let can_load_history = self.visible_count < HISTORY.len();
        let rows = self.rows();
        markup! {
            <div relative flex flex_col gap_4 w_full max_w={px(384.)}>
                <Card w_full h={px(560.)} gap_0>
                    <CardHeader gap_1 border_b_1 border_color={theme.border} pb_4>
                        <CardTitle>"Load History"</CardTitle>
                        <CardDescription>"Prepended messages keep your place."</CardDescription>
                        <CardAction>
                            <Tooltip
                                trigger=<Button
                                    variant={ButtonVariant::Outline}
                                    size={ButtonSize::Icon}
                                    disabled={self.visible_count == INITIAL_VISIBLE_COUNT}
                                    on_click={move |_, _, cx| reset.update(cx, |this, cx| this.reset(cx))}
                                >
                                    {Icon::new(IconName::RotateCw)}
                                </Button>
                            >
                                "Reset"
                            </Tooltip>
                        </CardAction>
                    </CardHeader>
                    <CardContent flex_1 min_h_0 overflow_hidden p_0>
                        <MessageScroller state={&self.scroller}>
                            <MessageScrollerContent p_4>{..rows}</MessageScrollerContent>
                            <MessageScrollerButton />
                        </MessageScroller>
                    </CardContent>
                    <CardFooter flex_col items_center gap_2>
                        <Button
                            variant={ButtonVariant::Secondary}
                            w_full
                            disabled={!can_load_history}
                            on_click={move |_, _, cx| load.update(cx, |this, cx| this.load_history(cx))}
                        >
                            if can_load_history {
                                "Load History"
                            } else {
                                "History Loaded"
                            }
                        </Button>
                        <div text_xs text_color={theme.muted_foreground}>
                            "Restore earlier messages while keeping your place."
                        </div>
                    </CardFooter>
                </Card>
                <div px_0p5 text_center text_xs text_color={theme.muted_foreground}>
                    "Click Load History to load the entire conversation"
                </div>
            </div>
        }
    }
}

fn row(index: usize, role: Role, text: &str) -> MessageScrollerItem {
    MessageScrollerItem::new()
        .message_id(format!("load-history-{index}"))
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
