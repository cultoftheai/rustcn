use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_group_count() -> impl IntoElement {
    markup! {
        <AvatarGroup grayscale=true count=<AvatarGroupCount>"+3"</AvatarGroupCount>>
            <Avatar image="images/shadcn.jpg" fallback="CN" />
            <Avatar image="images/maxleiter.png" fallback="LR" />
            <Avatar image="images/evilrabbit.png" fallback="ER" />
        </AvatarGroup>
    }
}
