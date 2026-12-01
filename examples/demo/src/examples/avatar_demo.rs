use gpui::{App, IntoElement, div, prelude::*, rgb};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_demo(cx: &App) -> impl IntoElement {
    let green = if cx.theme().mode() == ThemeMode::Dark {
        rgb(0x016630)
    } else {
        rgb(0x00a63e)
    };
    markup! {
        <div flex flex_row flex_wrap items_center gap_12>
            <Avatar image="images/shadcn.jpg" fallback="CN" grayscale=true />
            <Avatar
                image="images/evilrabbit.png"
                fallback="ER"
                badge=<AvatarBadge bg={green} />
            />
            <AvatarGroup grayscale=true count=<AvatarGroupCount>"+3"</AvatarGroupCount>>
                <Avatar image="images/shadcn.jpg" fallback="CN" />
                <Avatar image="images/maxleiter.png" fallback="LR" />
                <Avatar image="images/evilrabbit.png" fallback="ER" />
            </AvatarGroup>
        </div>
    }
}
