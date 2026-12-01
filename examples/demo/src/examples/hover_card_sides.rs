use std::time::Duration;

use gpui::{FontWeight, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn hover_card_sides() -> impl IntoElement {
    let sides = [
        (HoverCardSide::Left, "Left", "left"),
        (HoverCardSide::Top, "Top", "top"),
        (HoverCardSide::Bottom, "Bottom", "bottom"),
        (HoverCardSide::Right, "Right", "right"),
    ];
    markup! {
        <div flex flex_wrap justify_center gap_2>
            for (ix, (side, label, name)) in sides.into_iter().enumerate() {
                <HoverCard
                    id={("hover-card", ix)}
                    delay={Duration::from_millis(100)}
                    close_delay={Duration::from_millis(100)}
                    side={side}
                    trigger=<Button id={("side", ix)} variant={ButtonVariant::Outline}>{label}</Button>
                >
                    <div flex flex_col gap_1>
                        <div font_weight={FontWeight::MEDIUM}>"Hover Card"</div>
                        <div>{format!("This hover card appears on the {name} side of the trigger.")}</div>
                    </div>
                </HoverCard>
            }
        </div>
    }
}
