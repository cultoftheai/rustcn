use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_outline() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Outline}>"Outline"</Button>
    }
}
