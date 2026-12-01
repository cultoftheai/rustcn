use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_tooltip() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_4 py_12>
            <Bubble variant={BubbleVariant::Secondary}>
                <BubbleContent>"Did you remove the stale route?"</BubbleContent>
            </Bubble>
            <Bubble align={BubbleAlign::End}>
                <BubbleContent>"Yes, removed it from the registry."</BubbleContent>
                <BubbleReactions p_0>
                    <Tooltip
                        trigger=<Button
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::IconExtraSmall}
                        >
                            {Icon::new(IconName::Check)}
                        </Button>
                    >
                        "Read on Jan 5, 2026 at 4:32 PM"
                    </Tooltip>
                </BubbleReactions>
            </Bubble>
        </div>
    }
}
