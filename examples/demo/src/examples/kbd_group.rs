use gpui::{App, IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn kbd_group(cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col items_center gap_4>
            <div flex items_center gap_1 text_sm text_color={cx.theme().muted_foreground}>
                "Use"
                <KbdGroup>
                    <Kbd>"Ctrl + B"</Kbd>
                    <Kbd>"Ctrl + K"</Kbd>
                </KbdGroup>
                "to open the command palette"
            </div>
        </div>
    }
}
