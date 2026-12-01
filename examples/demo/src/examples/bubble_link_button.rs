use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_link_button() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>"How can I help you today?"</BubbleContent>
            </Bubble>
            <BubbleGroup>
                <Bubble variant={BubbleVariant::Tinted} align={BubbleAlign::End}>
                    <BubbleContent on_click={|_, _, cx| {
                        Toaster::add(Toast::new().title("You clicked forgot password"), cx);
                    }}>
                        "I forgot my password"
                    </BubbleContent>
                </Bubble>
                <Bubble variant={BubbleVariant::Tinted} align={BubbleAlign::End}>
                    <BubbleContent on_click={|_, _, cx| {
                        Toaster::add(Toast::new().title("You clicked help with subscription"), cx);
                    }}>
                        "I need help with my subscription"
                    </BubbleContent>
                </Bubble>
                <Bubble variant={BubbleVariant::Tinted} align={BubbleAlign::End}>
                    <BubbleContent on_click={|_, _, cx| {
                        Toaster::add(
                            Toast::new().title("You clicked something else. Talk to a human."),
                            cx,
                        );
                    }}>
                        "Something else. Talk to a human."
                    </BubbleContent>
                </Bubble>
            </BubbleGroup>
        </div>
    }
}
