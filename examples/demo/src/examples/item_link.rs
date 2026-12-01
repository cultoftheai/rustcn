use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn item_link() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_4>
            <Item on_click={|_, _, cx| cx.open_url("https://ui.shadcn.com/docs")}>
                <ItemContent>
                    <ItemTitle>"Visit our documentation"</ItemTitle>
                    <ItemDescription>"Learn how to get started with our components."</ItemDescription>
                </ItemContent>
                <ItemActions>{Icon::new(IconName::ChevronRight).size_4()}</ItemActions>
            </Item>
            <Item
                variant={ItemVariant::Outline}
                on_click={|_, _, cx| cx.open_url("https://ui.shadcn.com/docs/components/base/item")}
            >
                <ItemContent>
                    <ItemTitle>"External resource"</ItemTitle>
                    <ItemDescription>"Opens in a new tab with security attributes."</ItemDescription>
                </ItemContent>
                <ItemActions>{Icon::new(IconName::ExternalLink).size_4()}</ItemActions>
            </Item>
        </div>
    }
}
