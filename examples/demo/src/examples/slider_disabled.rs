use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn slider_disabled() -> impl IntoElement {
    markup! {
        <Slider value={[50.]} max={100.} step={1.} disabled={true} w_full max_w={px(320.)} />
    }
}
