use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn toggle_disabled() -> impl IntoElement {
    markup! {
        <div flex flex_wrap items_center gap_2>
            <Toggle disabled=true>"Disabled"</Toggle>
            <Toggle variant={ToggleVariant::Outline} disabled=true>"Disabled"</Toggle>
        </div>
    }
}
