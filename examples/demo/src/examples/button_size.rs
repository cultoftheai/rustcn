use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn button_size() -> impl IntoElement {
    markup! {
        <div flex items_start gap_8>
            <div flex items_start gap_2>
                <Button size={ButtonSize::ExtraSmall} variant={ButtonVariant::Outline}>
                    "Extra Small"
                </Button>
                <Button size={ButtonSize::IconExtraSmall} variant={ButtonVariant::Outline}>
                    {Icon::new(IconName::ArrowUpRight).size_3()}
                </Button>
            </div>
            <div flex items_start gap_2>
                <Button size={ButtonSize::Small} variant={ButtonVariant::Outline}>
                    "Small"
                </Button>
                <Button size={ButtonSize::IconSmall} variant={ButtonVariant::Outline}>
                    {Icon::new(IconName::ArrowUpRight)}
                </Button>
            </div>
            <div flex items_start gap_2>
                <Button variant={ButtonVariant::Outline}>"Default"</Button>
                <Button size={ButtonSize::Icon} variant={ButtonVariant::Outline}>
                    {Icon::new(IconName::ArrowUpRight)}
                </Button>
            </div>
            <div flex items_start gap_2>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Large}>
                    "Large"
                </Button>
                <Button size={ButtonSize::IconLarge} variant={ButtonVariant::Outline}>
                    {Icon::new(IconName::ArrowUpRight)}
                </Button>
            </div>
        </div>
    }
}
