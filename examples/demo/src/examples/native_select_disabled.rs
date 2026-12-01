use gpui::IntoElement;
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn native_select_disabled() -> impl IntoElement {
    markup! {
        <NativeSelect disabled=true>
            <NativeSelectOption value="">"Disabled"</NativeSelectOption>
            <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
            <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
            <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
        </NativeSelect>
    }
}
