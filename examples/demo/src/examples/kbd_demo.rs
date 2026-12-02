use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn kbd_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col items_center gap_4>
            <KbdGroup>
                <Kbd>"⌘"</Kbd>
                <Kbd>"⇧"</Kbd>
                <Kbd>"⌥"</Kbd>
                <Kbd>"⌃"</Kbd>
            </KbdGroup>
            <KbdGroup>
                <Kbd>"Ctrl"</Kbd>
                "+"
                <Kbd>"B"</Kbd>
            </KbdGroup>
        </div>
    }
}
