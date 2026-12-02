use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn textarea_button() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2 w_full max_w={px(320.)}>
            <Textarea placeholder="Type your message here." />
            <Button w_full>"Send message"</Button>
        </div>
    }
}
