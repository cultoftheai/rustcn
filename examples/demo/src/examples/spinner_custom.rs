use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_custom() -> impl IntoElement {
    markup! {
        <div flex items_center gap_4>
            <Spinner icon={IconName::Loader} />
        </div>
    }
}
