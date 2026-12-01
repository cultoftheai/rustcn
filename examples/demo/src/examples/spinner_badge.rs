use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_badge() -> impl IntoElement {
    markup! {
        <div flex items_center gap_4>
            <Badge spinner_start=<Spinner />>"Syncing"</Badge>
            <Badge variant={BadgeVariant::Secondary} spinner_start=<Spinner />>
                "Updating"
            </Badge>
            <Badge variant={BadgeVariant::Outline} spinner_start=<Spinner />>
                "Processing"
            </Badge>
        </div>
    }
}
