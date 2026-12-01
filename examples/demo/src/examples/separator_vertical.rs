use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn separator_vertical(cx: &App) -> impl IntoElement {
    markup! {
        <div flex h_5 items_center gap_4 text_size={cx.theme().text_sm} line_height={px(20.)}>
            <div>"Blog"</div>
            <Separator orientation={SeparatorOrientation::Vertical} />
            <div>"Docs"</div>
            <Separator orientation={SeparatorOrientation::Vertical} />
            <div>"Source"</div>
        </div>
    }
}
