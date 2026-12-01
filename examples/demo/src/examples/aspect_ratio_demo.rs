use gpui::{App, IntoElement, ObjectFit, black, div, img, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn aspect_ratio_demo(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <AspectRatio ratio={16. / 9.} w_full max_w={px(384.)} rounded={theme.radius_lg} bg={theme.muted} overflow_hidden>
            {img("images/shadcn1.png")
                .absolute()
                .inset_0()
                .size_full()
                .rounded(theme.radius_lg)
                .object_fit(ObjectFit::Cover)
                .grayscale(true)}
            if theme.mode() == ThemeMode::Dark {
                <div absolute inset_0 bg={black().opacity(0.8)} />
            }
        </AspectRatio>
    }
}
