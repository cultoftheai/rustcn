use std::time::Duration;

use gpui::{App, FontWeight, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn hover_card_basic(cx: &App) -> impl IntoElement {
    markup! {
        <HoverCard
            delay={Duration::from_millis(10)}
            close_delay={Duration::from_millis(100)}
            flex
            flex_col
            gap_0p5
            trigger=<Button variant={ButtonVariant::Link}>"Hover Here"</Button>
        >
            <div font_weight={FontWeight::SEMIBOLD}>"@nextjs"</div>
            <div>"The React Framework – created and maintained by @vercel."</div>
            <div mt_1 text_xs text_color={cx.theme().muted_foreground}>
                "Joined December 2021"
            </div>
        </HoverCard>
    }
}
