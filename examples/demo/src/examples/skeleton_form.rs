use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn skeleton_form() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(320.)} flex_col gap_7>
            <div flex flex_col gap_3>
                <Skeleton h_4 w_20 />
                <Skeleton h_8 w_full />
            </div>
            <div flex flex_col gap_3>
                <Skeleton h_4 w_24 />
                <Skeleton h_8 w_full />
            </div>
            <Skeleton h_8 w_24 />
        </div>
    }
}
