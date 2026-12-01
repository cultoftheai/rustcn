use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn tooltip_sides() -> impl IntoElement {
    let sides = [
        (TooltipSide::Left, "Left"),
        (TooltipSide::Top, "Top"),
        (TooltipSide::Bottom, "Bottom"),
        (TooltipSide::Right, "Right"),
    ];
    markup! {
        <div flex flex_wrap gap_2>
            for (ix, (side, label)) in sides.into_iter().enumerate() {
                <Tooltip
                    id={("tooltip", ix)}
                    side={side}
                    trigger=<Button id={("side", ix)} variant={ButtonVariant::Outline}>{label}</Button>
                >
                    "Add to library"
                </Tooltip>
            }
        </div>
    }
}
