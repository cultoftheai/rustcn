use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn badge_spinner() -> impl IntoElement {
    markup! {
        <div flex flex_wrap gap_2>
            <Badge variant={BadgeVariant::Destructive} spinner_start=<Spinner />>
                "Deleting"
            </Badge>
            <Badge variant={BadgeVariant::Secondary} spinner_end=<Spinner />>
                "Generating"
            </Badge>
        </div>
    }
}
