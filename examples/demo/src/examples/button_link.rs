use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_link() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Link}>"Link"</Button>
    }
}
