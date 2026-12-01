use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn item_size() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_6>
            <Item variant={ItemVariant::Outline}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Default Size"</ItemTitle>
                    <ItemDescription>"The standard size for most use cases."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant={ItemVariant::Outline} size={ItemSize::Small}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Small Size"</ItemTitle>
                    <ItemDescription>"A compact size for dense layouts."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant={ItemVariant::Outline} size={ItemSize::ExtraSmall}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Extra Small Size"</ItemTitle>
                    <ItemDescription>"The most compact size available."</ItemDescription>
                </ItemContent>
            </Item>
        </div>
    }
}
