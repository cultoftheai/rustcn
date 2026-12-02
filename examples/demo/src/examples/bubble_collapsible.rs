use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const TEXT: &str = "The accessibility review found two focus states that were visually too subtle in dark mode.\n\nI checked the dialog, menu, and drawer paths because each one renders focusable controls inside a layered surface.\n\nThe dialog and drawer are fine. The menu needs the hover and focus tokens split so keyboard focus stays visible when the pointer is not involved.\n\nI also recommend keeping the change in the style file instead of the primitive so the other themes can choose their own focus treatment later.";

const PREVIEW_LENGTH: usize = 180;

pub struct BubbleCollapsible {
    open: bool,
}

impl BubbleCollapsible {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for BubbleCollapsible {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let (text, label, chevron) = if self.open {
            (TEXT.to_string(), "Show less", IconName::ChevronUp)
        } else {
            (
                format!("{}...", &TEXT[..PREVIEW_LENGTH]),
                "Show more",
                IconName::ChevronDown,
            )
        };
        markup! {
            <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>"How can I help you today?"</BubbleContent>
                </Bubble>
                <Bubble variant={BubbleVariant::Muted} align={BubbleAlign::End}>
                    <BubbleContent>
                        <Collapsible>
                            <div>{text}</div>
                            <CollapsibleTrigger
                                open={self.open}
                                on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                                    this.open = open;
                                    cx.notify();
                                })}
                            >
                                <Button
                                    variant={ButtonVariant::Link}
                                    gap_1
                                    p_0
                                    text_color={cx.theme().muted_foreground}
                                    icon_end={chevron}
                                >
                                    {label}
                                </Button>
                            </CollapsibleTrigger>
                        </Collapsible>
                    </BubbleContent>
                </Bubble>
            </div>
        }
    }
}
