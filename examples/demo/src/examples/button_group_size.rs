use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_group_size() -> impl IntoElement {
    markup! {
        <div flex flex_col items_start gap_8>
            <ButtonGroup>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Small"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Button"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Group"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::IconSmall}>
                    {Icon::new(IconName::Plus)}
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant={ButtonVariant::Outline}>"Default"</Button>
                <Button variant={ButtonVariant::Outline}>"Button"</Button>
                <Button variant={ButtonVariant::Outline}>"Group"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Icon}>
                    {Icon::new(IconName::Plus)}
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Large}>"Large"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Large}>"Button"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Large}>"Group"</Button>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::IconLarge}>
                    {Icon::new(IconName::Plus)}
                </Button>
            </ButtonGroup>
        </div>
    }
}
