use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn tooltip_demo() -> impl IntoElement {
    markup! {
        <Tooltip trigger=<Button variant={ButtonVariant::Outline}>"Hover"</Button>>
            "Add to library"
        </Tooltip>
    }
}
