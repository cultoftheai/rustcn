use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn textarea_demo() -> impl IntoElement {
    markup! {
        <Textarea max_w={px(320.)} placeholder="Type your message here." />
    }
}
