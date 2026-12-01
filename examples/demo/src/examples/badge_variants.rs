use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn badge_variants() -> impl IntoElement {
    markup! {
        <div flex flex_wrap gap_2>
            <Badge>"Default"</Badge>
            <Badge variant={BadgeVariant::Secondary}>"Secondary"</Badge>
            <Badge variant={BadgeVariant::Destructive}>"Destructive"</Badge>
            <Badge variant={BadgeVariant::Outline}>"Outline"</Badge>
            <Badge variant={BadgeVariant::Ghost}>"Ghost"</Badge>
        </div>
    }
}
