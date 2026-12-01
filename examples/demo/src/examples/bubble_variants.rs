use gpui::{App, FontWeight, HighlightStyle, IntoElement, StyledText, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn bubble_variants(cx: &App) -> impl IntoElement {
    let markdown = StyledText::new(
        "Ghost bubbles work for assistant text, markdown, and other content that should not be framed.",
    )
    .with_highlights([(
        39..47,
        HighlightStyle {
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        },
    )]);
    let code = StyledText::new(
        "This is perfect for assistant messages that should not have a frame and can take the full width of the container. You can also render code in it.",
    )
    .with_highlights([(
        134..138,
        HighlightStyle {
            background_color: Some(cx.theme().muted),
            ..Default::default()
        },
    )]);
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_12 py_12>
            <Bubble>
                <BubbleContent>"This is the default primary bubble."</BubbleContent>
            </Bubble>
            <Bubble variant={BubbleVariant::Secondary} align={BubbleAlign::End}>
                <BubbleContent>"This is the secondary variant."</BubbleContent>
            </Bubble>
            <Bubble variant={BubbleVariant::Muted}>
                <BubbleContent>
                    "This one is muted. It uses a lower emphasis color for the chat bubble."
                </BubbleContent>
                <BubbleReactions>
                    <div>"👍"</div>
                </BubbleReactions>
            </Bubble>
            <Bubble variant={BubbleVariant::Tinted} align={BubbleAlign::End}>
                <BubbleContent>
                    "This one is tinted. The tint is a softer color derived from the primary color."
                </BubbleContent>
            </Bubble>
            <Bubble variant={BubbleVariant::Outline}>
                <BubbleContent>"We can also use an outlined variant."</BubbleContent>
            </Bubble>
            <Bubble variant={BubbleVariant::Destructive} align={BubbleAlign::End}>
                <BubbleContent>"Or a destructive variant with a reaction."</BubbleContent>
                <BubbleReactions>
                    <div>"🔥"</div>
                </BubbleReactions>
            </Bubble>
            <Bubble variant={BubbleVariant::Ghost}>
                <BubbleContent>
                    <div flex flex_col gap_4>
                        <div>{markdown}</div>
                        <div>{code}</div>
                        <div>"Ghost bubbles are full width and can take the full width of the container."</div>
                    </div>
                </BubbleContent>
            </Bubble>
        </div>
    }
}
