use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_group_orientation() -> impl IntoElement {
    markup! {
        <ButtonGroup orientation={ButtonGroupOrientation::Vertical}>
            <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                {Icon::new(IconName::Plus)}
            </Button>
            <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                {Icon::new(IconName::Minus)}
            </Button>
        </ButtonGroup>
    }
}
