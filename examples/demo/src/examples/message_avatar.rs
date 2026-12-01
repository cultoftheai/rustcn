use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn message_avatar() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_6 py_12>
            <Message avatar=<Avatar image="images/avatar-03.png" fallback="R" />>
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>"The build failed during dependency installation."</BubbleContent>
                </Bubble>
            </Message>
            <Message
                align={MessageAlign::End}
                avatar=<Avatar image="images/avatar-10.png" fallback="R" />
            >
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"Can you share the exact error?"</BubbleContent>
                </Bubble>
            </Message>
            <Message avatar=<Avatar image="images/avatar-03.png" fallback="R" />>
                <BubbleGroup>
                    <Bubble variant={BubbleVariant::Muted}>
                        <BubbleContent>"Here's the error from the logs"</BubbleContent>
                    </Bubble>
                    <Bubble variant={BubbleVariant::Muted}>
                        <BubbleContent>
                            "Something went wrong with the build. The libraries are not installed correctly. Try running the build again."
                        </BubbleContent>
                    </Bubble>
                </BubbleGroup>
            </Message>
        </div>
    }
}
