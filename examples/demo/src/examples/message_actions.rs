use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn message_actions(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Message
                footer=<div flex items_center>
                    <Button variant={ButtonVariant::Ghost} size={ButtonSize::Icon}>
                        {Icon::new(IconName::Copy)}
                    </Button>
                    <Button variant={ButtonVariant::Ghost} size={ButtonSize::Icon}>
                        {Icon::new(IconName::ThumbsUp)}
                    </Button>
                    <Button variant={ButtonVariant::Ghost} size={ButtonSize::Icon}>
                        {Icon::new(IconName::ThumbsDown)}
                    </Button>
                </div>
            >
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>
                        "The install failure is coming from the workspace package."
                    </BubbleContent>
                </Bubble>
            </Message>
            <Message
                align={MessageAlign::End}
                footer=<div flex items_center gap_2>
                    <div font_weight={FontWeight::NORMAL} text_color={cx.theme().destructive}>
                        "Failed to send"
                    </div>
                    <Button variant={ButtonVariant::Ghost} size={ButtonSize::IconExtraSmall}>
                        {Icon::new(IconName::RefreshCcw).size_3()}
                    </Button>
                </div>
            >
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"Okay drop me a link. Taking a look..."</BubbleContent>
                </Bubble>
            </Message>
        </div>
    }
}
