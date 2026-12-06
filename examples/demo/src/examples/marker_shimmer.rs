use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_shimmer() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Marker>{Shimmer::new("Thinking...")}</Marker>
            <Marker variant={MarkerVariant::Separator}>{Shimmer::new("Reading 4 files")}</Marker>
        </div>
    }
}
