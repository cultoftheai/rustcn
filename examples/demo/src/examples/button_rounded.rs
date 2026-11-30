use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_rounded() -> impl IntoElement {
    markup! {
        <div flex gap_2>
            <Button rounded_full>"Get Started"</Button>
            <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon} rounded_full>
                {Icon::new(IconName::ArrowUp)}
            </Button>
        </div>
    }
}
