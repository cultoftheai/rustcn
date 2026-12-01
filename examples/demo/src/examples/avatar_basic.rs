use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_basic() -> impl IntoElement {
    markup! {
        <Avatar image="images/shadcn.jpg" fallback="CN" grayscale=true />
    }
}
