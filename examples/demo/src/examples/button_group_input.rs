use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_group_input() -> impl IntoElement {
    markup! {
        <ButtonGroup>
            <Input placeholder="Search..." w={px(191.)} />
            <Button variant={ButtonVariant::Outline}>
                {Icon::new(IconName::Search)}
            </Button>
        </ButtonGroup>
    }
}
