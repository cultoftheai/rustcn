use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn badge_demo() -> impl IntoElement {
    markup! {
        <div flex w_full flex_wrap justify_center gap_2>
            <Badge>"Badge"</Badge>
            <Badge variant={BadgeVariant::Secondary}>"Secondary"</Badge>
            <Badge variant={BadgeVariant::Destructive}>"Destructive"</Badge>
            <Badge variant={BadgeVariant::Outline}>"Outline"</Badge>
        </div>
    }
}
