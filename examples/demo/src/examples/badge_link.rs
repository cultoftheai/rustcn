use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn badge_link() -> impl IntoElement {
    markup! {
        <Badge
            icon_end={IconName::ArrowUpRight}
            on_click={|_, _, cx| cx.open_url("https://ui.shadcn.com/docs/components/base/badge")}
        >
            "Open Link"
        </Badge>
    }
}
