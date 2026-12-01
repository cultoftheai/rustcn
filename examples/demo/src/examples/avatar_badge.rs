use gpui::{App, IntoElement, prelude::*, rgb};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn avatar_badge(cx: &App) -> impl IntoElement {
    let green = if cx.theme().mode() == ThemeMode::Dark {
        rgb(0x016630)
    } else {
        rgb(0x00a63e)
    };
    markup! {
        <Avatar image="images/shadcn.jpg" fallback="CN" badge=<AvatarBadge bg={green} /> />
    }
}
