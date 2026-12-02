use gpui::{Context, Entity, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputOtpDemo {
    otp: Entity<InputOtpState>,
}

impl InputOtpDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let otp = cx.new(|cx| {
            let mut otp = InputOtpState::new(cx);
            otp.set_value("123456", cx);
            otp
        });
        Self { otp }
    }
}

impl Render for InputOtpDemo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <InputOtp state={&self.otp} max_length={6}>
                <InputOtpGroup>
                    <InputOtpSlot index={0} />
                    <InputOtpSlot index={1} />
                    <InputOtpSlot index={2} />
                    <InputOtpSlot index={3} />
                    <InputOtpSlot index={4} />
                    <InputOtpSlot index={5} />
                </InputOtpGroup>
            </InputOtp>
        }
    }
}
