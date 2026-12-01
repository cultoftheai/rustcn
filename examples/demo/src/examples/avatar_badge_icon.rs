use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_badge_icon() -> impl IntoElement {
    markup! {
        <Avatar
            image="images/pranathip.png"
            fallback="PP"
            grayscale=true
            badge=<AvatarBadge icon={IconName::Plus} />
        />
    }
}
