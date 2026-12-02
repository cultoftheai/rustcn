use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_group_split() -> impl IntoElement {
    markup! {
        <ButtonGroup>
            <Button variant={ButtonVariant::Secondary}>"Button"</Button>
            <ButtonGroupSeparator />
            <Button variant={ButtonVariant::Secondary} size={ButtonSize::Icon}>
                {Icon::new(IconName::Plus)}
            </Button>
        </ButtonGroup>
    }
}
