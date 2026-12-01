use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn item_demo() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_6>
            <Item variant={ItemVariant::Outline}>
                <ItemContent>
                    <ItemTitle>"Basic Item"</ItemTitle>
                    <ItemDescription>"A simple item with title and description."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Action"</Button>
                </ItemActions>
            </Item>
            <Item variant={ItemVariant::Outline} size={ItemSize::Small}>
                <ItemMedia>{Icon::new(IconName::BadgeCheck).size_5()}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Your profile has been verified."</ItemTitle>
                </ItemContent>
                <ItemActions>{Icon::new(IconName::ChevronRight).size_4()}</ItemActions>
            </Item>
        </div>
    }
}
