use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_reactions() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_12 py_12>
            <Bubble variant={BubbleVariant::Muted} align={BubbleAlign::End}>
                <BubbleContent>"I don't need tests, I know my code works."</BubbleContent>
                <BubbleReactions align={BubbleAlign::Start}>
                    <div>"👍"</div>
                    <div>"😮"</div>
                </BubbleReactions>
            </Bubble>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>
                    "Bold. Fine I'll add some tests. I'll let you know when they're done."
                </BubbleContent>
                <BubbleReactions>
                    <div>"👀"</div>
                    <div>"🚀"</div>
                    <div>"+2"</div>
                </BubbleReactions>
            </Bubble>
            <Bubble align={BubbleAlign::End}>
                <BubbleContent>
                    "Tests passed on the first try. All 142 of them. Looking good!"
                </BubbleContent>
                <BubbleReactions side={BubbleSide::Top} align={BubbleAlign::Start}>
                    <div>"🎉"</div>
                    <div>"👏"</div>
                </BubbleReactions>
            </Bubble>
            <Bubble variant={BubbleVariant::Destructive}>
                <BubbleContent>"Are you sure I can run this command?"</BubbleContent>
                <BubbleReactions p_0>
                    <Button
                        variant={ButtonVariant::Ghost}
                        size={ButtonSize::ExtraSmall}
                        on_click={|_, _, cx| {
                            Toaster::add(
                                Toast::new()
                                    .kind(ToastKind::Success)
                                    .title("You clicked yes, running command..."),
                                cx,
                            );
                        }}
                    >
                        "Yes, run it"
                    </Button>
                </BubbleReactions>
            </Bubble>
        </div>
    }
}
