use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn skeleton_table() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(384.)} flex_col gap_2>
            for index in 0..5usize {
                <div flex gap_4>
                    <Skeleton id={("name", index)} h_4 flex_1 />
                    <Skeleton id={("amount", index)} h_4 w_24 />
                    <Skeleton id={("status", index)} h_4 w_20 />
                </div>
            }
        </div>
    }
}
