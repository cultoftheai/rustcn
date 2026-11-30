use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_destructive() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Destructive}>"Destructive"</Button>
    }
}
