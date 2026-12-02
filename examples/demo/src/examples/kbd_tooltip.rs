use gpui::{IntoElement, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn kbd_tooltip() -> impl IntoElement {
    markup! {
        <div flex flex_wrap gap_4>
            <div flex>
                <Tooltip
                    has_kbd={true}
                    trigger=<Button variant={ButtonVariant::Outline} rounded_r_none>"Save"</Button>
                >
                    "Save Changes"
                    <Kbd in_tooltip={true}>"S"</Kbd>
                </Tooltip>
                <Tooltip
                    has_kbd={true}
                    trigger=<Button variant={ButtonVariant::Outline} rounded_l_none border_l_0>"Print"</Button>
                >
                    "Print Document"
                    <KbdGroup>
                        <Kbd in_tooltip={true}>"Ctrl"</Kbd>
                        <Kbd in_tooltip={true}>"P"</Kbd>
                    </KbdGroup>
                </Tooltip>
            </div>
        </div>
    }
}
