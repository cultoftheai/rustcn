use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn tooltip_keyboard() -> impl IntoElement {
    markup! {
        <Tooltip
            has_kbd={true}
            trigger=<Button variant={ButtonVariant::Outline} size={ButtonSize::IconSmall}>
                {Icon::new(IconName::Save)}
            </Button>
        >
            "Save Changes"
            <Kbd in_tooltip={true}>"S"</Kbd>
        </Tooltip>
    }
}
