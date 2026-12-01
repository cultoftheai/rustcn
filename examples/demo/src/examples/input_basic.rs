use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn input_basic() -> impl IntoElement {
    markup! {
        <Input max_w={px(320.)} placeholder="Enter text" />
    }
}
