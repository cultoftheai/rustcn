use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_size() -> impl IntoElement {
    markup! {
        <div flex items_center gap_6>
            <Spinner size_3 />
            <Spinner size_4 />
            <Spinner size_6 />
            <Spinner size_8 />
        </div>
    }
}
