use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn select_disabled() -> impl IntoElement {
    markup! {
        <Select disabled=true value={None} trigger=<SelectTrigger w_full max_w={px(192.)} />>
            <SelectContent>
                <SelectGroup>
                    <SelectItem>"Select a fruit"</SelectItem>
                    <SelectItem value="apple">"Apple"</SelectItem>
                    <SelectItem value="banana">"Banana"</SelectItem>
                    <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    <SelectItem value="grapes" disabled=true>"Grapes"</SelectItem>
                    <SelectItem value="pineapple">"Pineapple"</SelectItem>
                </SelectGroup>
            </SelectContent>
        </Select>
    }
}
