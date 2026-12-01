use gpui::{FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn message_header_footer() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Message header="Olivia">
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>"I already checked the logs."</BubbleContent>
                </Bubble>
            </Message>
            <Message
                align={MessageAlign::End}
                footer=<div flex gap_1>
                    "Read"
                    <div font_weight={FontWeight::NORMAL}>"Yesterday"</div>
                </div>
            >
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>
                        "Send the report to the team. Ping @shadcn if you need help."
                    </BubbleContent>
                </Bubble>
            </Message>
        </div>
    }
}
