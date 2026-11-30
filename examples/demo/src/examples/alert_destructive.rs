use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn alert_destructive() -> impl IntoElement {
    markup! {
        <Alert
            variant={AlertVariant::Destructive}
            max_w={px(448.)}
            icon={Icon::new(IconName::CircleAlert)}
            title="Payment failed"
            description="Your payment could not be processed. Please check your payment method and try again."
        />
    }
}
