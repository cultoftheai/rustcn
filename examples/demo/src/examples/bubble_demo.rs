use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Bubble align={BubbleAlign::End}>
                <BubbleContent>"Hey there! what's up?"</BubbleContent>
            </Bubble>
            <BubbleGroup>
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>"Hey! Want to see chat bubbles?"</BubbleContent>
                </Bubble>
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>
                        "I can group messages, switch sides, and keep the whole thread easy to scan."
                    </BubbleContent>
                    <BubbleReactions>
                        <div>"👍"</div>
                    </BubbleReactions>
                </Bubble>
            </BubbleGroup>
            <Bubble align={BubbleAlign::End}>
                <BubbleContent>"Sure. Hit me with your best demo."</BubbleContent>
            </Bubble>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>
                    "Yes. You are reading a demo that is demoing itself. Very meta. Very on-brand."
                </BubbleContent>
                <BubbleReactions>
                    <div>"👍"</div>
                    <div>"🔥"</div>
                    <div>"👀"</div>
                    <div>"+2"</div>
                </BubbleReactions>
            </Bubble>
        </div>
    }
}
