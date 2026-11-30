use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn alert_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_4 w_full max_w={px(448.)}>
            <Alert
                icon={Icon::new(IconName::CircleCheck)}
                title="Payment successful"
                description="Your payment of $29.99 has been processed. A receipt has been sent to your email address."
            />
            <Alert
                icon={Icon::new(IconName::Info)}
                title="New feature available"
                description="We've added dark mode support. You can enable it in your account settings."
            />
        </div>
    }
}
