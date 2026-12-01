use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn item_icon() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(512.)} flex_col gap_6>
            <Item variant={ItemVariant::Outline}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::ShieldAlert)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Security Alert"</ItemTitle>
                    <ItemDescription>"New login detected from unknown device."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size={ButtonSize::Small} variant={ButtonVariant::Outline}>"Review"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
