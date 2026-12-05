use gpui::{App, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn link_demo(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <div flex flex_col items_center gap_4 text_size={theme.text_sm}>
            <Link>"Forgot your password?"</Link>
            <div flex text_color={theme.muted_foreground}>
                "Don't have an account? "
                <Link underline hover_text_color={theme.primary}>"Sign up"</Link>
            </div>
        </div>
    }
}
