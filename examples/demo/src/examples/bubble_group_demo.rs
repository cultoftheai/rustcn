use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_group_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>"Can you tell me what's the issue?"</BubbleContent>
            </Bubble>
            <BubbleGroup>
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"You tell me!"</BubbleContent>
                </Bubble>
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"It worked yesterday. You broke it!"</BubbleContent>
                </Bubble>
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"Find the bug and fix it."</BubbleContent>
                    <BubbleReactions align={BubbleAlign::Start}>
                        <div>"👀"</div>
                    </BubbleReactions>
                </Bubble>
            </BubbleGroup>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>
                    "Want me to diff yesterday's you against today's you? It's a bit embarrassing."
                </BubbleContent>
            </Bubble>
        </div>
    }
}
