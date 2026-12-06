use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Marker icon={Icon::new(IconName::GitBranch)}>"Switched to a new branch"</Marker>
            <Marker icon=<Spinner />>{Shimmer::new("Thinking...")}</Marker>
            <Marker variant={MarkerVariant::Separator}>"Conversation compacted"</Marker>
            <Marker icon={Icon::new(IconName::Search)}>"Explored 4 files"</Marker>
        </div>
    }
}
