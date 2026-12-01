use gpui::{FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn message_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_6 py_12>
            <Message
                align={MessageAlign::End}
                avatar=<Avatar image="images/avatar-10.png" fallback="ME" />
            >
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"Deploying to prod real quick."</BubbleContent>
                </Bubble>
            </Message>
            <Message avatar=<Avatar image="images/avatar-02.png" fallback="R" />>
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>"It's 4:55 PM. On a Friday."</BubbleContent>
                </Bubble>
            </Message>
            <Message
                align={MessageAlign::End}
                avatar=<Avatar image="images/avatar-10.png" fallback="ME" />
                footer="Delivered"
            >
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"It's a one-line change."</BubbleContent>
                </Bubble>
            </Message>
            <Message avatar=<Avatar image="images/avatar-02.png" fallback="R" />>
                <BubbleGroup>
                    <Bubble variant={BubbleVariant::Muted}>
                        <BubbleContent>"It's always a one-line change 😭."</BubbleContent>
                    </Bubble>
                    <Bubble variant={BubbleVariant::Muted}>
                        <BubbleContent>"Alright, let me take a look."</BubbleContent>
                        <BubbleReactions>
                            <div>"👍"</div>
                        </BubbleReactions>
                    </Bubble>
                </BubbleGroup>
            </Message>
            <Marker>
                <div flex gap_1>
                    <div font_weight={FontWeight::MEDIUM}>"Oliver"</div>
                    "is typing..."
                </div>
            </Marker>
        </div>
    }
}
