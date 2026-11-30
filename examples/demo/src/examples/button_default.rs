use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_default() -> impl IntoElement {
    markup! {
        <Button>"Button"</Button>
    }
}
