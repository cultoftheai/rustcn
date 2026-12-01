use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn marker_link_button() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Marker link=true icon={Icon::new(IconName::GitBranch)}>"View the pull request"</Marker>
            <Marker
                icon={Icon::new(IconName::RotateCcw)}
                on_click={|_, _, cx| {
                    Toaster::add(Toast::new().title("You clicked the revert button"), cx);
                }}
            >
                "Revert this change"
            </Marker>
        </div>
    }
}
