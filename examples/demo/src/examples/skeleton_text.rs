use gpui::{IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn skeleton_text() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(320.)} flex_col gap_2>
            <Skeleton h_4 w_full />
            <Skeleton h_4 w_full />
            <Skeleton h_4 w={relative(0.75)} />
        </div>
    }
}
