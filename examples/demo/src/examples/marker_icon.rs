use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_icon() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_12 py_12>
            <Marker icon={Icon::new(IconName::GitBranch)}>"Switched to a new branch"</Marker>
            <Marker variant={MarkerVariant::Separator} icon={Icon::new(IconName::Search)}>
                "Explored 4 files"
            </Marker>
            <Marker flex_col icon={Icon::new(IconName::BookOpenCheck)}>"Syncing completed"</Marker>
        </div>
    }
}
