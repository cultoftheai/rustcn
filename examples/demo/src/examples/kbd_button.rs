use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn kbd_button() -> impl IntoElement {
    markup! {
        <Button variant={ButtonVariant::Outline} pr_2>
            "Accept"
            <Kbd relative left={px(2.)}>"⏎"</Kbd>
        </Button>
    }
}
