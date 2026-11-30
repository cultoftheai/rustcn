use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn alert_basic() -> impl IntoElement {
    markup! {
        <Alert
            max_w={px(448.)}
            icon={Icon::new(IconName::CircleCheck)}
            title="Account updated successfully"
            description="Your profile information has been saved. Changes will be reflected immediately."
        />
    }
}
