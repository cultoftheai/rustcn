use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_variants() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Marker>"A default marker for inline notes."</Marker>
            <Marker variant={MarkerVariant::Separator}>"A separator marker"</Marker>
            <Marker variant={MarkerVariant::Border}>"A border marker for row boundaries."</Marker>
        </div>
    }
}
