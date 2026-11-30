use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_secondary() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Secondary}>"Secondary"</Button>
    }
}
