use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_separator() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Marker variant={MarkerVariant::Separator}>"Today"</Marker>
            <Marker variant={MarkerVariant::Separator}>"Worked for 42s"</Marker>
            <Marker variant={MarkerVariant::Separator}>"Conversation compacted"</Marker>
        </div>
    }
}
