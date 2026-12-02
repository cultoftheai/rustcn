use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn progress_label() -> impl IntoElement {
    markup! {
        <Progress value={56.} label="Upload progress" show_value=true w_full max_w={px(384.)} />
    }
}
