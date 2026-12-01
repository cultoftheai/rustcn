use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn badge_icon() -> impl IntoElement {
    markup! {
        <div flex flex_wrap gap_2>
            <Badge variant={BadgeVariant::Secondary} icon_start={IconName::BadgeCheck}>
                "Verified"
            </Badge>
            <Badge variant={BadgeVariant::Outline} icon_end={IconName::Bookmark}>
                "Bookmark"
            </Badge>
        </div>
    }
}
