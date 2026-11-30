use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_ghost() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Ghost}>"Ghost"</Button>
    }
}
