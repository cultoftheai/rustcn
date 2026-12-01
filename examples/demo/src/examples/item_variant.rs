use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn item_variant() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_6>
            <Item>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Default Variant"</ItemTitle>
                    <ItemDescription>"Transparent background with no border."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant={ItemVariant::Outline}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Outline Variant"</ItemTitle>
                    <ItemDescription>"Outlined style with a visible border."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant={ItemVariant::Muted}>
                <ItemMedia variant={ItemMediaVariant::Icon}>{Icon::new(IconName::Inbox)}</ItemMedia>
                <ItemContent>
                    <ItemTitle>"Muted Variant"</ItemTitle>
                    <ItemDescription>"Muted background for secondary content."</ItemDescription>
                </ItemContent>
            </Item>
        </div>
    }
}
