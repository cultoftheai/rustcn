use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn skeleton_avatar() -> impl IntoElement {
    markup! {
        <div flex items_center gap_4>
            <Skeleton size_10 flex_shrink_0 rounded_full />
            <div flex flex_col gap_2>
                <Skeleton h_4 w={px(150.)} />
                <Skeleton h_4 w={px(100.)} />
            </div>
        </div>
    }
}
