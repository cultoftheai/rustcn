use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn alert_action() -> impl IntoElement {
    markup! {
        <Alert
            max_w={px(448.)}
            title="Dark mode is now available"
            description="Enable it under your profile settings to get started."
            action=<Button size={ButtonSize::ExtraSmall}>"Enable"</Button>
        />
    }
}
