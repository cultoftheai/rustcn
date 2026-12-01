use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn tooltip_disabled() -> impl IntoElement {
    markup! {
        <Tooltip trigger=<Button variant={ButtonVariant::Outline} disabled=true>"Disabled"</Button>>
            "This feature is currently unavailable"
        </Tooltip>
    }
}
