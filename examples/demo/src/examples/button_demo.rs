use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_demo() -> impl IntoElement {
    markup! {
        <div flex flex_wrap items_center gap_2>
            <Button variant={ButtonVariant::Outline}>"Button"</Button>
            <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                {Icon::new(IconName::ArrowUp)}
            </Button>
        </div>
    }
}
