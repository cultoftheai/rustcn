use gpui::{App, IntoElement, black, div, img, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn aspect_ratio_demo(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <AspectRatio ratio={16. / 9.} w_full max_w={px(384.)} rounded={theme.radius_lg} bg={theme.muted}>
            {img(cover_image("images/shadcn1.png", 16. / 9.))
                .absolute()
                .inset_0()
                .size_full()
                .rounded(theme.radius_lg)
                .grayscale(true)}
            if theme.mode() == ThemeMode::Dark {
                <div absolute inset_0 rounded={theme.radius_lg} bg={black().opacity(0.8)} />
            }
        </AspectRatio>
    }
}
