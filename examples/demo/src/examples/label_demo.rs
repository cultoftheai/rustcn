use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn label_demo() -> impl IntoElement {
    markup! {
        <div flex gap_2>
            <Label>"Accept terms and conditions"</Label>
        </div>
    }
}
