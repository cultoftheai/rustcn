use gpui::{AnyElement, Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const MESSAGES: [(bool, &str); 4] = [
    (true, "Rename the button component to action."),
    (
        false,
        "Renamed Button to Action in components/ui/button.tsx.",
    ),
    (true, "Update the docs to match."),
    (false, "Updated the Button page to say Action."),
];

const CHECKPOINT: usize = 1;

pub struct CheckpointDemo {
    visible: usize,
}

impl CheckpointDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            visible: MESSAGES.len(),
        }
    }

    fn message(&self, ix: usize) -> AnyElement {
        let (user, text) = MESSAGES[ix];
        if user {
            return markup! {
                <Message align={MessageAlign::End}>
                    <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                        <BubbleContent>{text}</BubbleContent>
                    </Bubble>
                </Message>
            }
            .into_any_element();
        }
        markup! {
            <Message>
                <div>{text}</div>
            </Message>
        }
        .into_any_element()
    }

    fn checkpoint(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let can_restore = CHECKPOINT < self.visible - 1;
        markup! {
            <Marker variant={MarkerVariant::Separator}>
                <div flex items_center gap_2>
                    "Button renamed"
                    if can_restore {
                        <Button
                            variant={ButtonVariant::Outline}
                            size={ButtonSize::ExtraSmall}
                            on_click={cx.listener(|this, _, _, cx| {
                                this.visible = CHECKPOINT + 1;
                                cx.notify();
                            })}
                        >
                            "Restore"
                        </Button>
                    }
                </div>
            </Marker>
        }
    }
}

impl Render for CheckpointDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div flex flex_col w_full max_w={px(384.)} min_h={px(288.)} gap_4 py_6>
                <div flex flex_col flex_1 gap_4>
                    for ix in 0..self.visible {
                        {self.message(ix)}
                        if ix == CHECKPOINT {
                            {self.checkpoint(cx)}
                        }
                    }
                </div>
                if self.visible < MESSAGES.len() {
                    <div flex>
                        <Button
                            variant={ButtonVariant::Outline}
                            size={ButtonSize::Small}
                            on_click={cx.listener(|this, _, _, cx| {
                                this.visible = MESSAGES.len();
                                cx.notify();
                            })}
                        >
                            "Continue"
                        </Button>
                    </div>
                }
            </div>
        }
    }
}
