use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_group() -> impl IntoElement {
    markup! {
        <AvatarGroup grayscale=true>
            <Avatar image="images/shadcn.jpg" fallback="CN" />
            <Avatar image="images/maxleiter.png" fallback="LR" />
            <Avatar image="images/evilrabbit.png" fallback="ER" />
        </AvatarGroup>
    }
}
