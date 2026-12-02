use gpui::{IntoElement, div, prelude::*, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn switch_disabled() -> impl IntoElement {
    markup! {
        <div flex items_center gap_2>
            <Switch id="switch-disabled-unchecked" disabled=true />
            <Label line_height={relative(1.375)} disabled=true>"Disabled"</Label>
        </div>
    }
}
