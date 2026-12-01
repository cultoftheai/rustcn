use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_border() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_3 py_12>
            <Marker variant={MarkerVariant::Border} icon={Icon::new(IconName::GitBranch)}>
                "Switched to release-candidate"
            </Marker>
            <Marker variant={MarkerVariant::Border} icon={Icon::new(IconName::Search)}>
                "Reviewed 8 related files"
            </Marker>
            <Marker variant={MarkerVariant::Border} icon={Icon::new(IconName::FileText)}>
                "Opened implementation notes"
            </Marker>
        </div>
    }
}
