use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn message_group() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_6 py_12>
            <MessageGroup>
                <Message avatar={div()}>
                    <Bubble variant={BubbleVariant::Muted}>
                        <BubbleContent>"I checked the registry addresses."</BubbleContent>
                    </Bubble>
                </Message>
                <Message avatar=<Avatar image="images/avatar-02.png" fallback="CN" />>
                    <Bubble variant={BubbleVariant::Muted}>
                        <BubbleContent>
                            "The component and example JSON now live under the UI registry."
                        </BubbleContent>
                    </Bubble>
                </Message>
            </MessageGroup>
        </div>
    }
}
