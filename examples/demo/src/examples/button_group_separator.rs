use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_group_separator() -> impl IntoElement {
    markup! {
        <ButtonGroup>
            <Button variant={ButtonVariant::Secondary} size={ButtonSize::Small}>"Copy"</Button>
            <ButtonGroupSeparator />
            <Button variant={ButtonVariant::Secondary} size={ButtonSize::Small}>"Paste"</Button>
        </ButtonGroup>
    }
}
