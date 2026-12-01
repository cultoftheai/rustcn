use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_inline() -> impl IntoElement {
    markup! {
        <div flex flex_row items_center gap_2 w_full max_w={px(320.)}>
            <Input placeholder="Search..." />
            <Button>"Search"</Button>
        </div>
    }
}
