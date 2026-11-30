use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_icon() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
            {Icon::new(IconName::CircleFadingArrowUp)}
        </Button>
    }
}
