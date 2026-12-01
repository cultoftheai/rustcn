use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_status() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Marker icon=<Spinner />>"Compacting conversation"</Marker>
            <Marker variant={MarkerVariant::Separator} icon=<Spinner />>"Running tests"</Marker>
        </div>
    }
}
