use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_alignment() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>
                    "This bubble is aligned to the start. This is the default alignment."
                </BubbleContent>
            </Bubble>
            <Bubble align={BubbleAlign::End}>
                <BubbleContent>
                    "This bubble is aligned to the end. Use this for user messages."
                </BubbleContent>
            </Bubble>
        </div>
    }
}
