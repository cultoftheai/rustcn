use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn skeleton_demo() -> impl IntoElement {
    markup! {
        <div flex items_center gap_4>
            <Skeleton size_12 rounded_full />
            <div flex flex_col gap_2>
                <Skeleton h_4 w={px(250.)} />
                <Skeleton h_4 w={px(200.)} />
            </div>
        </div>
    }
}
