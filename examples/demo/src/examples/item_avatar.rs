use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn item_avatar() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(512.)} flex_col gap_6>
            <Item variant={ItemVariant::Outline}>
                <ItemMedia>
                    <Avatar size={AvatarSize::Large} image="images/evilrabbit.png" fallback="ER" />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Evil Rabbit"</ItemTitle>
                    <ItemDescription>"Last seen 5 months ago"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size={ButtonSize::IconSmall} variant={ButtonVariant::Outline} rounded_full>
                        {Icon::new(IconName::Plus)}
                    </Button>
                </ItemActions>
            </Item>
            <Item variant={ItemVariant::Outline}>
                <ItemMedia>
                    <AvatarGroup grayscale=true>
                        <Avatar image="images/shadcn.jpg" fallback="CN" />
                        <Avatar image="images/maxleiter.png" fallback="LR" />
                        <Avatar image="images/evilrabbit.png" fallback="ER" />
                    </AvatarGroup>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"No Team Members"</ItemTitle>
                    <ItemDescription>"Invite your team to collaborate on this project."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size={ButtonSize::Small} variant={ButtonVariant::Outline}>"Invite"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}
