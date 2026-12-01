use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_size() -> impl IntoElement {
    markup! {
        <div flex flex_wrap items_center gap_2>
            <Avatar
                size={AvatarSize::Small}
                image="images/shadcn.jpg"
                fallback="CN"
                grayscale=true
            />
            <Avatar image="images/shadcn.jpg" fallback="CN" grayscale=true />
            <Avatar
                size={AvatarSize::Large}
                image="images/shadcn.jpg"
                fallback="CN"
                grayscale=true
            />
        </div>
    }
}
